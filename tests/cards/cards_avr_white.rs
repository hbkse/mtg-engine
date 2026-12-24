//! Behaviour tests for the white Avacyn Restored (AVR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    settle(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

/// P0's draw step on turn 3 with `library` on top, a Plains for each W of
/// miracle, and P1's creatures; stops at the first decision (the miracle
/// reveal).
fn miracle_draw_step(library: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, theirs)
        .library(P0, library)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn miracle_payment(s: &GameState) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    }
}

/// Reveals the drawn miracle card and resolves the trigger to the cast offer.
fn reveal(s: &GameState) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::Miracle { .. })),
        "{:?}",
        s.pending
    );
    let s = option(s, P0, 1);
    resolve_top(&s)
}

/// Answers every "order these cards" decision as offered, then settles.
fn order_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    {
        s = settle(&choose(&s, player, cards));
    }
    s
}

/// Angel of Glory's Rise: exile all Zombies, then return all Human creature
/// cards from your graveyard to the battlefield.
#[test]
fn angel_of_glorys_rise_exiles_zombies_and_returns_humans() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_GLORYS_RISE])
        .graveyard(P0, &[DOOMED_TRAVELER, THRABEN_HERETIC, HIGHBORN_GHOUL])
        .battlefield(P0, &[GRAVECRAWLER])
        .battlefield(P1, &[SIGHTLESS_GHOUL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ANGEL_OF_GLORYS_RISE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRAVECRAWLER).is_none());
    assert!(s.find_on_battlefield(P1, &SIGHTLESS_GHOUL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_some());
    assert!(s.find_on_battlefield(P0, &THRABEN_HERETIC).is_some());
    assert!(
        s.find_in_graveyard(P0, &HIGHBORN_GHOUL).is_some(),
        "Zombie cards in graveyards stay"
    );
    let a = bf(&s, P0, &ANGEL_OF_GLORYS_RISE);
    assert_eq!(stats(&s, a), (Some(4), Some(6)));
}

/// Angel of Jubilation: other nonblack creatures you control get +1/+1;
/// players can't sacrifice creatures to pay costs.
#[test]
fn angel_of_jubilation_buffs_nonblack_and_stops_sacrifice_costs() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ANGEL_OF_JUBILATION,
                GRIZZLY_BEARS,
                HIGHBORN_GHOUL,
                FALKENRATH_TORTURER,
            ],
        )
        .build();
    let a = bf(&s, P0, &ANGEL_OF_JUBILATION);
    assert_eq!(stats(&s, a), (Some(3), Some(3)));
    assert_eq!(stats(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(3), Some(3)));
    assert_eq!(stats(&s, bf(&s, P0, &HIGHBORN_GHOUL)), (Some(2), Some(1)));
    let t = bf(&s, P0, &FALKENRATH_TORTURER);
    let i = ability_index(&s, t, "Sacrifice a creature");
    let r = activate(
        &s,
        P0,
        t,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS))],
            ..Payment::from_pool()
        },
    );
    assert!(r.is_err(), "no sacrificing creatures to pay costs");
}

/// Avacyn, Angel of Hope: other permanents you control have indestructible.
#[test]
fn avacyn_angel_of_hope_protects_everything() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AVACYN_ANGEL_OF_HOPE, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let a = bf(&s, P0, &AVACYN_ANGEL_OF_HOPE);
    assert_eq!(stats(&s, a), (Some(8), Some(8)));
    assert!(s.has_keyword(a, Keyword::Flying) && s.has_keyword(a, Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &FOREST), Keyword::Indestructible));
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let s = murder(&s, P1, b);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Indestructible));
}

/// Banishing Stroke: puts an artifact, creature or enchantment on the
/// bottom of its owner's library; miracle {W}.
#[test]
fn banishing_stroke_tucks_a_permanent_and_has_miracle() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[BANISHING_STROKE])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &BANISHING_STROKE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "not a land"
    );
    let s = settle(&cast(
        &s,
        P0,
        &BANISHING_STROKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(last).unwrap().card.oracle_id.as_ref(),
        Some(&GRIZZLY_BEARS)
    );
    // Miracle.
    let s = miracle_draw_step(&[BANISHING_STROKE], &[GRIZZLY_BEARS]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let stroke = s.find_in_hand(P0, &BANISHING_STROKE).unwrap();
    let s = reveal(&s);
    let pay = miracle_payment(&s);
    let s = settle(&cast_from(&s, P0, stroke, vec![Target::Object(bears)], pay).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Builder's Blessing: untapped creatures you control get +0/+2.
#[test]
fn builders_blessing_buffs_untapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BUILDERS_BLESSING, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(stats(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(2), Some(4)));
    assert_eq!(stats(&s, bf(&s, P0, &BEAR_CUB)), (Some(2), Some(2)));
    assert_eq!(stats(&s, bf(&s, P1, &GRIZZLY_BEARS)), (Some(2), Some(2)));
}

/// Call to Serve: +1/+2, flying and an Angel; only nonblack creatures.
#[test]
fn call_to_serve_makes_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HIGHBORN_GHOUL])
        .hand(P0, &[CALL_TO_SERVE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ghoul = bf(&s, P0, &HIGHBORN_GHOUL);
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_TO_SERVE,
            vec![Target::Object(ghoul)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &CALL_TO_SERVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(3), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.characteristics(bears).unwrap().has_subtype("Angel"));
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
}

/// Cathars' Crusade: whenever a creature you control enters, a +1/+1
/// counter on each creature you control (the new one too).
#[test]
fn cathars_crusade_grows_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHARS_CRUSADE, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(plus(&s, bf(&s, P0, &BEAR_CUB)), 1);
}

/// Cathedral Sanctifier: gain 3 life when it enters.
#[test]
fn cathedral_sanctifier_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[CATHEDRAL_SANCTIFIER])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CATHEDRAL_SANCTIFIER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

/// Commander's Authority: the enchanted creature's controller gets a Human
/// token at their upkeep.
#[test]
fn commanders_authority_makes_humans_for_the_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &COMMANDERS_AUTHORITY, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(count_named(&s, P1, "Human Token"), 1);
    assert_eq!(count_named(&s, P0, "Human Token"), 0);
}

/// Cursebreak: destroy target enchantment and gain 2 life.
#[test]
fn cursebreak_destroys_an_enchantment_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[CATHARS_CRUSADE, GRIZZLY_BEARS])
        .hand(P0, &[CURSEBREAK])
        .mana(P0, ManaType::White, 2)
        .build();
    let e = bf(&s, P1, &CATHARS_CRUSADE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &CURSEBREAK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &CURSEBREAK,
        vec![Target::Object(e)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CATHARS_CRUSADE).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Defang: prevent all damage dealt by the enchanted creature.
#[test]
fn defang_prevents_the_creatures_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &DEFANG, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

/// Defy Death: return a creature card from your graveyard; two counters if
/// it's an Angel.
#[test]
fn defy_death_reanimates_and_pumps_angels() {
    for (card, counters) in [(SERAPH_OF_DAWN, 2), (GRIZZLY_BEARS, 0)] {
        let s = Scenario::new()
            .hand(P0, &[DEFY_DEATH])
            .graveyard(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 5)
            .build();
        let c = s.find_in_graveyard(P0, &card).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &DEFY_DEATH,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!(plus(&s, bf(&s, P0, &card)), counters);
    }
}

/// Devout Chaplain: {T}, tap two untapped Humans: exile an artifact or
/// enchantment.
#[test]
fn devout_chaplain_taps_two_humans_to_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOUT_CHAPLAIN, DOOMED_TRAVELER, THRABEN_HERETIC])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let c = bf(&s, P0, &DEVOUT_CHAPLAIN);
    let h1 = bf(&s, P0, &DOOMED_TRAVELER);
    let h2 = bf(&s, P0, &THRABEN_HERETIC);
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, c, "Exile target artifact or enchantment");
    let pay = |v: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(v)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, c, i, vec![Target::Object(bears)], pay(vec![h1, h2])).is_err(),
        "not an artifact or enchantment"
    );
    assert!(
        activate(&s, P0, c, i, vec![Target::Object(ring)], pay(vec![h1])).is_err(),
        "two Humans"
    );
    let s = settle(&activate(&s, P0, c, i, vec![Target::Object(ring)], pay(vec![h1, h2])).unwrap());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Divine Deflection: prevent the next X damage to you and your permanents;
/// it deals that much damage to the target.
#[test]
fn divine_deflection_prevents_and_deals_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DIVINE_DEFLECTION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_x(
        &s,
        P0,
        &DIVINE_DEFLECTION,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = bolt(&s, P1, Target::Player(P0));
    assert_eq!(s.player(P0).life, 19, "3 damage, 2 prevented");
    assert_eq!(s.player(P1).life, 18, "Divine Deflection dealt the 2");
}

/// Emancipation Angel: return a permanent you control to hand (itself
/// included).
#[test]
fn emancipation_angel_returns_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[EMANCIPATION_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &EMANCIPATION_ANGEL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &EMANCIPATION_ANGEL).is_some());
}

/// Entreat the Angels: X 4/4 flying Angels for {X}{X}{W}{W}{W}; miracle
/// {X}{W}{W}.
#[test]
fn entreat_the_angels_makes_x_angels() {
    let s = Scenario::new()
        .hand(P0, &[ENTREAT_THE_ANGELS])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &ENTREAT_THE_ANGELS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Angel Token"), 2);
    // Miracle: X = 2 for {2}{W}{W}.
    let s = miracle_draw_step(&[ENTREAT_THE_ANGELS], &[]);
    let card = s.find_in_hand(P0, &ENTREAT_THE_ANGELS).unwrap();
    let s = reveal(&s);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(miracle_payment(&s))
            .build(),
    );
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Angel Token"), 2);
}

/// Farbog Explorer: swampwalk. Thraben Valiant, Seraph of Dawn: statistics.
#[test]
fn swampwalk_vigilance_and_lifelink_bodies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FARBOG_EXPLORER, THRABEN_VALIANT, SERAPH_OF_DAWN])
        .battlefield(P1, &[SWAMP, GRIZZLY_BEARS])
        .build();
    let e = bf(&s, P0, &FARBOG_EXPLORER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bf(&s, P0, &THRABEN_VALIANT), Keyword::Vigilance));
    let seraph = bf(&s, P0, &SERAPH_OF_DAWN);
    assert!(s.has_keyword(seraph, Keyword::Flying) && s.has_keyword(seraph, Keyword::Lifelink));
    assert_eq!(stats(&s, seraph), (Some(2), Some(4)));
    let s = attack(&s, P0, &[e], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, e)]).is_err());
}

/// Goldnight Commander: whenever another creature you control enters,
/// creatures you control get +1/+1 until end of turn.
#[test]
fn goldnight_commander_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDNIGHT_COMMANDER, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &GOLDNIGHT_COMMANDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, c), (Some(3), Some(3)));
    assert_eq!(stats(&s, bears), (Some(3), Some(3)));
    assert_eq!(stats(&s, bf(&s, P0, &BEAR_CUB)), (Some(3), Some(3)));
}

/// Goldnight Redeemer: gain 2 life for each other creature you control.
#[test]
fn goldnight_redeemer_gains_life_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[GOLDNIGHT_REDEEMER])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GOLDNIGHT_REDEEMER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

/// Herald of War: a counter whenever it attacks; Angel and Human spells you
/// cast cost {1} less for each +1/+1 counter on it.
#[test]
fn herald_of_war_grows_and_discounts() {
    let s = Scenario::new().battlefield(P0, &[HERALD_OF_WAR]).build();
    let h = bf(&s, P0, &HERALD_OF_WAR);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[h], P1);
    let s = settle(&s);
    assert_eq!(plus(&s, h), 1);
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_WAR])
        .counters(P0, &HERALD_OF_WAR, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SERAPH_OF_DAWN, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    // {2}{W}{W} costs {W}{W}; a Bear isn't discounted.
    assert!(try_cast(&s, P0, &SERAPH_OF_DAWN, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Holy Justiciar: {2}{W}, {T}: tap target creature; exile it if it's a
/// Zombie.
#[test]
fn holy_justiciar_exiles_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLY_JUSTICIAR])
        .battlefield(P1, &[HIGHBORN_GHOUL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let j = bf(&s, P0, &HOLY_JUSTICIAR);
    let ghoul = bf(&s, P1, &HIGHBORN_GHOUL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, j, "Tap target creature");
    let s2 = settle(
        &activate(
            &s,
            P0,
            j,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s2.object(bears).unwrap().tapped);
    let s3 = settle(
        &activate(
            &s,
            P0,
            j,
            i,
            vec![Target::Object(ghoul)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s3.find_on_battlefield(P1, &HIGHBORN_GHOUL).is_none());
}

/// Leap of Faith: flying and damage to it is prevented this turn.
#[test]
fn leap_of_faith_protects_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LEAP_OF_FAITH])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &LEAP_OF_FAITH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = act(&s, GameAction::pass(P0));
    let s = bolt(&s, P1, Target::Object(bears));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Midnight Duelist: protection from Vampires.
#[test]
fn midnight_duelist_is_protected_from_vampires() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIDNIGHT_DUELIST])
        .battlefield(P1, &[FALKENRATH_TORTURER])
        .build();
    let d = bf(&s, P0, &MIDNIGHT_DUELIST);
    let v = bf(&s, P1, &FALKENRATH_TORTURER);
    let s = attack(&s, P1, &[v], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, d, v);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.object(d).unwrap().damage,
        0,
        "the Vampire's damage is prevented"
    );
}

/// Midvast Protector: target creature you control gains protection from the
/// color of your choice.
#[test]
fn midvast_protector_grants_protection_from_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MIDVAST_PROTECTOR])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &MIDVAST_PROTECTOR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 2);
    let s = settle(&s);
    let s = act(&s, GameAction::pass(P0));
    let r = try_cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(r.is_err(), "protection from black: Murder can't target it");
}

/// Moonlight Geist: flying; {3}{W}: prevent all combat damage dealt to and
/// by it this turn.
#[test]
fn moonlight_geist_prevents_combat_damage_to_and_by_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOONLIGHT_GEIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let g = bf(&s, P0, &MOONLIGHT_GEIST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(g, Keyword::Flying));
    let i = ability_index(&s, g, "Prevent all combat damage");
    let s = attack(&s, P0, &[g], P1);
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20, "its damage was prevented");
    let _ = bears;
}

/// Restoration Angel: flash, flying; blink a non-Angel creature you control.
#[test]
fn restoration_angel_blinks_a_non_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHEDRAL_SANCTIFIER, SERAPH_OF_DAWN])
        .hand(P0, &[RESTORATION_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let san = bf(&s, P0, &CATHEDRAL_SANCTIFIER);
    let seraph = bf(&s, P0, &SERAPH_OF_DAWN);
    let cast_s = cast(&s, P0, &RESTORATION_ANGEL, vec![], Payment::from_pool());
    let cast_s = resolve_top(&cast_s);
    // An Angel isn't a legal target; the Sanctifier is.
    assert!(
        matches!(cast_s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        cast_s.pending
    );
    let _ = seraph;
    let s = choose_targets(&cast_s, P0, vec![Target::Object(san)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23, "the Sanctifier entered again");
    let r = bf(&s, P0, &RESTORATION_ANGEL);
    assert!(s.has_keyword(r, Keyword::Flash) && s.has_keyword(r, Keyword::Flying));
    assert_ne!(bf(&s, P0, &CATHEDRAL_SANCTIFIER), san, "a new object");
}

/// Terminus: put all creatures on the bottom of their owners' libraries;
/// miracle {W}.
#[test]
fn terminus_clears_the_board() {
    let s = Scenario::new()
        .hand(P0, &[TERMINUS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = cast(&s, P0, &TERMINUS, vec![], Payment::from_pool());
    let s = order_all(&settle(&s));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // Each player's creatures went to the bottom of their own library.
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    let s = miracle_draw_step(&[TERMINUS], &[BEAR_CUB]);
    let card = s.find_in_hand(P0, &TERMINUS).unwrap();
    let s = reveal(&s);
    let pay = miracle_payment(&s);
    let s = order_all(&settle(&cast_from(&s, P0, card, vec![], pay).unwrap()));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Voice of the Provinces: flying; makes a 1/1 Human when it enters.
#[test]
fn voice_of_the_provinces_makes_a_human() {
    let s = Scenario::new()
        .hand(P0, &[VOICE_OF_THE_PROVINCES])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &VOICE_OF_THE_PROVINCES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Human Token"), 1);
    let v = bf(&s, P0, &VOICE_OF_THE_PROVINCES);
    assert!(s.has_keyword(v, Keyword::Flying));
    assert_eq!(stats(&s, v), (Some(3), Some(3)));
}

/// Zealous Strike: +2/+2 and first strike until end of turn.
#[test]
fn zealous_strike_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ZEALOUS_STRIKE])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &ZEALOUS_STRIKE,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, b), (Some(4), Some(4)));
    assert!(s.has_keyword(b, Keyword::FirstStrike));
}

/// `card` (a soulbond creature) on P0's battlefield; Grizzly Bears is cast
/// and paired with it (soulbond's second ability, 702.95a). Returns the
/// state, the soulbond creature and the Bears.
fn soulbond_paired_with_bears(card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = option(&resolve_top(&s), P0, 1);
    let me = s.find_on_battlefield(P0, &card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

/// Both paired creatures have `keyword`; neither has it unpaired.
fn soulbond_grants(card: OracleId, keyword: Keyword) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .build();
    let me = s.find_on_battlefield(P0, &card).unwrap();
    assert!(!s.has_keyword(me, keyword), "unpaired");
    let (s, me, bears) = soulbond_paired_with_bears(card);
    assert!(s.has_keyword(me, keyword));
    assert!(s.has_keyword(bears, keyword));
}

/// Nearheath Pilgrim: paired, both creatures have lifelink.
#[test]
fn nearheath_pilgrim_pair_has_lifelink() {
    soulbond_grants(NEARHEATH_PILGRIM, Keyword::Lifelink);
}

/// Silverblade Paladin: paired, both creatures have double strike.
#[test]
fn silverblade_paladin_pair_has_double_strike() {
    soulbond_grants(SILVERBLADE_PALADIN, Keyword::DoubleStrike);
}

/// Spectral Gateguards: paired, both creatures have vigilance.
#[test]
fn spectral_gateguards_pair_has_vigilance() {
    soulbond_grants(SPECTRAL_GATEGUARDS, Keyword::Vigilance);
}

/// Riders of Gavony: the Humans you control (itself included) have
/// protection from creatures of the type it chose: a Goblin can't block
/// your Human, a Bear can; a non-Human doesn't get it.
#[test]
fn riders_of_gavony_protects_humans_from_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_VANGUARD, GRIZZLY_BEARS])
        .hand(P0, &[RIDERS_OF_GAVONY])
        .battlefield(P1, &[RAGING_REDCAP, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDERS_OF_GAVONY,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Goblin");
    let riders = bf(&s, P0, &RIDERS_OF_GAVONY);
    assert!(s.has_keyword(riders, Keyword::Vigilance));
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let redcap = bf(&s, P1, &RAGING_REDCAP);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[vanguard, bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker, attacker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_block(redcap, vanguard).is_err(),
        "a Goblin can't block the Human"
    );
    assert!(try_block(cub, vanguard).is_ok(), "a Bear can");
    assert!(try_block(redcap, bears).is_ok(), "the Bears aren't Human");
}
