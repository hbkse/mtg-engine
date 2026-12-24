//! Behaviour tests for the black Prophecy (PCY) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Both players' answers to "any player may pay", the active one's first.
fn answers(s: &GameState, p0: Option<Payment>, p1: Option<Payment>) -> GameState {
    pay(&pay(s, P0, p0), P1, p1)
}

fn from_pool() -> Option<Payment> {
    Some(Payment::from_pool())
}

/// Rhystic Tutor: finds any card unless a player pays {2}.
#[test]
fn rhystic_tutor_searches_unless_someone_pays() {
    let s = Scenario::new()
        .hand(P0, &[RHYSTIC_TUTOR])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RHYSTIC_TUTOR, vec![], Payment::from_pool()));
    let paid = answers(&s, None, from_pool());
    assert_eq!(paid.pending, None);
    assert!(paid.player(P0).hand.is_empty());
    let s = answers(&s, None, None);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Soul Strings: exactly two creature cards return unless a player pays X.
#[test]
fn soul_strings_returns_two_creatures_unless_someone_pays_x() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_STRINGS])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 3)
        .build();
    let card = |c| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let both = vec![card(&GRIZZLY_BEARS), card(&HILL_GIANT)];
    let strings = s.find_in_hand(P0, &SOUL_STRINGS).unwrap();
    let with = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, strings)
                .targets(targets)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(both[..1].to_vec()).is_err());
    let s = resolve_top(&with(both).unwrap());
    let paid = answers(&s, None, from_pool());
    assert_eq!(paid.player(P1).mana_pool.total(), 1);
    assert!(paid.player(P0).hand.is_empty());
    assert_eq!(answers(&s, None, None).player(P0).hand.len(), 2);
}

/// Nakaya Shade: {B}: +1/+1 unless a player pays {2}, its own controller
/// included.
#[test]
fn nakaya_shade_grows_unless_someone_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[NAKAYA_SHADE])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let shade = s.find_on_battlefield(P0, &NAKAYA_SHADE).unwrap();
    let black = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], black).unwrap());
    let size = |s: &GameState| (s.power(shade).unwrap(), s.toughness(shade).unwrap());
    assert_eq!(size(&answers(&s, None, None)), (2, 2));
    assert_eq!(size(&answers(&s, None, from_pool())), (1, 1));
    assert_eq!(size(&answers(&s, from_pool(), None)), (1, 1));
}

const P1: PlayerId = PlayerId(1);

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn all_on(s: &GameState, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
        })
        .collect()
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn start(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment)
}

#[test]
fn agent_of_shauku_pumps_for_mana_and_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_SHAUKU, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let agent = on(&s, P0, &AGENT_OF_SHAUKU);
    let land = on(&s, P0, &SWAMP);
    let s = start(
        &s,
        P0,
        agent,
        "+2/+0",
        vec![Target::Object(agent)],
        paying(vec![AdditionalCost::Sacrifice(land)]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.power(agent), Some(3));
    assert_eq!(s.toughness(agent), Some(1));
}

fn elemental_upkeep() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BOG_ELEMENTAL, SWAMP, FOREST])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

#[test]
fn bog_elemental_is_sacrificed_unless_a_land_is() {
    let s = elemental_upkeep();
    let land = on(&s, P0, &SWAMP);
    let paid = choose(&s, P0, vec![land]);
    assert!(paid.find_on_battlefield(P0, &BOG_ELEMENTAL).is_some());
    assert!(paid.find_in_graveyard(P0, &SWAMP).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &BOG_ELEMENTAL).is_some());
}

#[test]
fn bog_elemental_has_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_ELEMENTAL])
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 1)
        .build();
    let elemental = on(&s, P0, &BOG_ELEMENTAL);
    let t = vec![Target::Object(elemental)];
    assert!(try_cast(&s, P0, &SWORDS_TO_PLOWSHARES, t, pool()).is_err());
}

#[test]
fn bog_glider_searches_for_a_small_mercenary() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_GLIDER, SWAMP])
        .library(P0, &[AGENT_OF_SHAUKU, GRIZZLY_BEARS])
        .build();
    let glider = on(&s, P0, &BOG_GLIDER);
    let land = on(&s, P0, &SWAMP);
    let s = start(
        &s,
        P0,
        glider,
        "Search your library",
        vec![],
        paying(vec![AdditionalCost::Sacrifice(land)]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    let card = find_in_library(&s, P0, &AGENT_OF_SHAUKU).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_on_battlefield(P0, &AGENT_OF_SHAUKU).is_some());
}

#[test]
fn chilling_apparition_regenerates_and_makes_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILLING_APPARITION])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let spirit = on(&s, P0, &CHILLING_APPARITION);
    let s2 = start(&s, P0, spirit, "Regenerate", vec![], pool()).unwrap();
    let t = vec![Target::Object(spirit)];
    let s2 = cast(&resolve_stack(&s2), P0, &LIGHTNING_BOLT, t, pool());
    let s2 = resolve_stack(&s2);
    assert!(s2.find_on_battlefield(P0, &CHILLING_APPARITION).is_some());
    let s = hit_unblocked(&s, spirit);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

fn puppets(lands: &[OracleId], step: Step) -> GameState {
    Scenario::new()
        .step(step)
        .graveyard(P0, &[COFFIN_PUPPETS])
        .battlefield(P0, lands)
        .build()
}

fn raise(s: &GameState) -> Result<GameState, InvalidAction> {
    let card = s.find_in_graveyard(P0, &COFFIN_PUPPETS).unwrap();
    let lands: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .take(2)
        .map(AdditionalCost::Sacrifice)
        .collect();
    start(s, P0, card, "Return this card", vec![], paying(lands))
}

#[test]
fn coffin_puppets_returns_even_if_the_last_swamp_is_sacrificed() {
    let s = puppets(&[SWAMP, FOREST], Step::Upkeep);
    let s = resolve_stack(&raise(&s).unwrap());
    assert!(s.find_on_battlefield(P0, &COFFIN_PUPPETS).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

#[test]
fn coffin_puppets_needs_a_swamp_and_your_upkeep() {
    assert!(raise(&puppets(&[FOREST, FOREST], Step::Upkeep)).is_err());
    assert!(raise(&puppets(&[SWAMP, FOREST], Step::PrecombatMain)).is_err());
}

fn charmer_blocked() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_CHARMER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let charmer = on(&s, P0, &DEATH_CHARMER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[charmer], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(bears, charmer)]).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

#[test]
fn death_charmer_drains_the_damaged_creatures_controller() {
    let s = charmer_blocked();
    assert_eq!(pay(&s, P1, None).player(P1).life, 18);
}

#[test]
fn death_charmer_can_be_paid_off() {
    // The mana empties between steps, so pay from lands.
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_CHARMER])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let charmer = on(&s, P0, &DEATH_CHARMER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[charmer], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(bears, charmer)]).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let lands = all_on(&s, &FOREST);
    let s = pay(&s, P1, Some(Payment::tap(&lands)));
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn despoil_destroys_a_land_and_its_controller_loses_two_life() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[DESPOIL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let land = on(&s, P1, &FOREST);
    let s = resolve_stack(&cast(&s, P0, &DESPOIL, vec![Target::Object(land)], pool()));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn endbringers_revel_may_be_used_by_an_opponent_at_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ENDBRINGERS_REVEL])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Black, 4)
        .build();
    let revel = on(&s, P0, &ENDBRINGERS_REVEL);
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let t = vec![Target::Object(card)];
    let r = start(&s, P1, revel, "graveyard", t, pool()).unwrap();
    assert!(resolve_stack(&r).find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn endbringers_revel_is_refused_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[ENDBRINGERS_REVEL])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let revel = on(&s, P0, &ENDBRINGERS_REVEL);
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let t = vec![Target::Object(card)];
    assert!(start(&s, P0, revel, "graveyard", t, pool()).is_err());
}

#[test]
fn fen_stalker_has_fear_only_without_untapped_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FEN_STALKER, SWAMP])
        .build();
    let stalker = on(&s, P0, &FEN_STALKER);
    assert!(!s.has_keyword(stalker, Keyword::Fear));
    let land = on(&s, P0, &SWAMP);
    let s = activate_for_mana_tapping(&s, land);
    assert!(s.has_keyword(stalker, Keyword::Fear));
}

fn activate_for_mana_tapping(s: &GameState, land: ObjectId) -> GameState {
    activate(s, P0, land, 0, vec![], pool()).unwrap()
}

fn flay() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[FLAY])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &FLAY, vec![Target::Player(P1)], pool());
    resolve_top(&s)
}

#[test]
fn flay_takes_a_second_card_unless_the_player_pays() {
    let s = flay();
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(pay(&s, P1, Some(pool())).player(P1).hand.len(), 2);
    assert_eq!(pay(&s, P1, None).player(P1).hand.len(), 1);
}

#[test]
fn greel_discards_x_cards_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[GREEL_MIND_RAKER])
        .hand(P0, &[SWAMP, SWAMP])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let greel = on(&s, P0, &GREEL_MIND_RAKER);
    let discards: Vec<_> = s
        .player(P0)
        .hand
        .iter()
        .map(|c| AdditionalCost::Discard(*c))
        .collect();
    let i = ability_index(&s, greel, "at random");
    let t = vec![Target::Player(P1)];
    let one = paying(vec![discards[0].clone()]);
    assert!(activate_x(&s, P0, greel, i, t.clone(), one, 2).is_err());
    let s = activate_x(&s, P0, greel, i, t, paying(discards), 2).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.object(greel).unwrap().tapped);
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).map(|s| resolve_stack(&s))
}

fn printed(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::default()
    }
}

#[test]
fn greels_caress_has_flash_and_shrinks_power_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GREELS_CARESS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GREELS_CARESS,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, giant), (0, 3));
}

#[test]
fn noxious_field_lets_the_land_deal_damage_to_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, WHITE_KNIGHT])
        .hand(P0, &[NOXIOUS_FIELD])
        .mana(P0, ManaType::Black, 3)
        .build();
    let swamp = bf(&s, P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOXIOUS_FIELD,
        vec![obj(swamp)],
        Payment::from_pool(),
    ));
    let s = run(&s, P0, swamp, "deals 1 damage to each creature", vec![]).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert!(s.object(swamp).unwrap().tapped);
    // The land is colorless: protection from black doesn't help.
    let knight = bf(&s, P1, &WHITE_KNIGHT);
    assert_eq!(s.object(knight).unwrap().damage, 1);
}

#[test]
fn noxious_field_enchants_only_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[NOXIOUS_FIELD])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &NOXIOUS_FIELD,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn outbreak_shrinks_the_chosen_type_and_may_discard_a_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .hand(P0, &[OUTBREAK, SWAMP, FOREST])
        .build();
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let wrong = printed(vec![AdditionalCost::Discard(forest)]);
    assert!(try_cast(&s, P0, &OUTBREAK, vec![], wrong).is_err());
    assert!(try_cast(&s, P0, &OUTBREAK, vec![], printed(vec![])).is_err());

    let cost = printed(vec![AdditionalCost::Discard(swamp)]);
    let s = resolve_top(&cast(&s, P0, &OUTBREAK, vec![], cost));
    let s = name(&s, P0, "Elf");
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    assert!(s.find_in_hand(P0, &SWAMP).is_none());
}

#[test]
fn pit_raptor_and_whipstitched_zombie_ask_for_upkeep_payment() {
    for (card, black, other) in [(PIT_RAPTOR, 2, 2), (WHIPSTITCHED_ZOMBIE, 1, 0)] {
        for pays in [true, false] {
            let s = Scenario::new()
                .active_player(P1)
                .turn(2)
                .step(Step::End)
                .battlefield(P0, std::slice::from_ref(&card))
                .unknown_library(P0, 5)
                .build();
            let s = advance_until(&s, |s| {
                s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
            });
            let mut s = resolve_top(&s);
            s = Scenario::new().mana(P0, ManaType::Black, black).add_to(&s);
            s = Scenario::new()
                .mana(P0, ManaType::Colorless, other)
                .add_to(&s);
            let s = pay(&s, P0, pays.then(Payment::from_pool));
            assert_eq!(s.find_on_battlefield(P0, &card).is_some(), pays);
        }
    }
}

#[test]
fn pit_raptor_is_a_flying_first_striker() {
    let s = Scenario::new().battlefield(P0, &[PIT_RAPTOR]).build();
    let id = bf(&s, P0, &PIT_RAPTOR);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

#[test]
fn plague_fiend_destroys_what_it_damages_unless_paid() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[PLAGUE_FIEND])
            .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let fiend = bf(&s, P0, &PLAGUE_FIEND);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = attack(&s, P0, &[fiend], P1);
        let s = to_declare_blockers(&s);
        let s = block(&s, P1, giant, fiend);
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = resolve_top(&s);
        let mut s = s;
        s = Scenario::new().mana(P1, ManaType::Colorless, 2).add_to(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        assert_eq!(s.find_on_battlefield(P1, &HILL_GIANT).is_some(), pays);
    }
}

#[test]
fn rebel_informer_bottoms_a_rebel_and_shrugs_off_white() {
    let s = Scenario::new()
        .battlefield(P0, &[REBEL_INFORMER])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::White, 1)
        .build();
    let informer = bf(&s, P0, &REBEL_INFORMER);
    let s2 = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s2,
            P1,
            &SWORDS_TO_PLOWSHARES,
            vec![obj(informer)],
            Payment::from_pool()
        )
        .is_err()
    );
    // "Nontoken Rebel": itself will do.
    let s = run(&s, P0, informer, "on the bottom", vec![obj(informer)]).unwrap();
    assert!(s.find_on_battlefield(P0, &REBEL_INFORMER).is_none());
    assert!(find_in_library(&s, P0, &REBEL_INFORMER).is_some());
}

#[test]
fn rebel_informer_cannot_target_a_non_rebel() {
    let s = Scenario::new()
        .battlefield(P0, &[REBEL_INFORMER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let informer = bf(&s, P0, &REBEL_INFORMER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(run(&s, P0, informer, "on the bottom", vec![obj(bears)]).is_err());
}

#[test]
fn rhystic_syphon_drains_unless_the_target_pays() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[FOREST, FOREST, FOREST])
            .hand(P0, &[RHYSTIC_SYPHON])
            .mana(P0, ManaType::Black, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RHYSTIC_SYPHON,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let mut s = s;
        s = Scenario::new().mana(P1, ManaType::Colorless, 3).add_to(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        let (a, b) = if pays { (20, 20) } else { (25, 15) };
        assert_eq!((s.player(P0).life, s.player(P1).life), (a, b));
    }
}

#[test]
fn steal_strength_needs_two_different_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[STEAL_STRENGTH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let twice = vec![obj(bears), obj(bears)];
    assert!(try_cast(&s, P0, &STEAL_STRENGTH, twice, Payment::from_pool()).is_err());
    let targets = vec![obj(bears), obj(giant)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEAL_STRENGTH,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, giant), (2, 2));
}

#[test]
fn wall_of_vipers_takes_the_creature_it_blocks_and_any_player_may_activate() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_VIPERS])
        .step(Step::DeclareAttackers)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wall = bf(&s, P1, &WALL_OF_VIPERS);
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = to_declare_blockers(&s);
    let mut s = block(&s, P1, wall, giant);
    s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    // The unblocked attacker isn't a legal target.
    assert!(run(&s, P0, wall, "Destroy this creature", vec![obj(bears)]).is_err());
    let s = run(&s, P0, wall, "Destroy this creature", vec![obj(giant)]).unwrap();
    assert!(s.find_on_battlefield(P1, &WALL_OF_VIPERS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Coffin Puppets exiled in response: a new object the ability doesn't find
/// (rule 400.7).
#[test]
fn coffin_puppets_exiled_in_response_stays_exiled() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .graveyard(P0, &[COFFIN_PUPPETS])
        .battlefield(P0, &[SWAMP, FOREST])
        .hand(P0, &[CREMATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &COFFIN_PUPPETS).unwrap();
    let s = raise(&s).unwrap();
    let s = resolve_stack(&cast(&s, P0, &CREMATE, vec![obj(card)], pool()));
    assert!(s.find_on_battlefield(P0, &COFFIN_PUPPETS).is_none());
}

/// P0's Drudge Skeletons attacks and the Wall blocks it; P0 has a regeneration
/// shield on it, {3} from lands and a Lightning Bolt each player could cast.
fn vipers_block_skeletons() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DRUDGE_SKELETONS, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[WALL_OF_VIPERS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .step(Step::DeclareAttackers)
        .build();
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    let wall = bf(&s, P1, &WALL_OF_VIPERS);
    let s = to_declare_blockers(&attack(&s, P0, &[skeletons], P1));
    (block(&s, P1, wall, skeletons), skeletons, wall)
}

fn bolt(s: &GameState, target: ObjectId) -> GameState {
    let mountain = all_on(s, &MOUNTAIN)
        .into_iter()
        .find(|m| !s.object(*m).unwrap().tapped)
        .unwrap();
    let pay = Payment::tap(&[mountain]);
    resolve_top(&cast(s, P0, &LIGHTNING_BOLT, vec![obj(target)], pay))
}

/// Wall of Vipers: an attacker that regenerated was removed from combat, so
/// the Wall isn't blocking it any more (rule 506.4).
#[test]
fn wall_of_vipers_cant_target_an_attacker_that_left_combat() {
    let (mut s, skeletons, wall) = vipers_block_skeletons();
    s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = run(&s, P0, skeletons, "Regenerate", vec![]).unwrap();
    let mut s = bolt(&s, skeletons);
    assert!(!s.object(skeletons).unwrap().is_attacking());
    s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    assert!(run(&s, P0, wall, "Destroy this creature", vec![obj(skeletons)]).is_err());
}

/// Wall of Vipers gone in response: the creature it was blocking as it left
/// is still destroyed (rules 113.7a, 608.2h).
#[test]
fn wall_of_vipers_gone_in_response_still_destroys_the_attacker() {
    let (mut s, skeletons, wall) = vipers_block_skeletons();
    s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let s = start(
        &s,
        P0,
        wall,
        "Destroy this creature",
        vec![obj(skeletons)],
        pool(),
    )
    .unwrap();
    let s = bolt(&bolt(&s, wall), wall);
    assert!(s.find_on_battlefield(P1, &WALL_OF_VIPERS).is_none());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &DRUDGE_SKELETONS).is_none());
}
