//! Streets of New Capenna, multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Ziatora's Envoy hits P1 for 5 with `top` on top of P0's library, the
/// trigger resolving up to its first decision (or the end).
fn envoy_hits(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ZIATORAS_ENVOY])
        .library(P0, &[top.clone(), SWAMP])
        .unknown_library(P1, 5)
        .build();
    let envoy = s.find_on_battlefield(P0, &ZIATORAS_ENVOY).unwrap();
    resolve_top(&hit_unblocked(&s, envoy))
}

/// Ziatora's Envoy: a spell on top with mana value up to the damage dealt
/// is cast free.
#[test]
fn ziatoras_envoy_casts_the_top_spell_free() {
    let s = envoy_hits(&GIRDER_GOONS);
    assert_eq!(s.player(P1).life, 15);
    let card = find_in_library(&s, P0, &GIRDER_GOONS).expect("still on top while asked");
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GIRDER_GOONS).is_some());
    assert!(s.player(P0).hand.is_empty());
}

/// Ziatora's Envoy: declined, the card goes to the hand.
#[test]
fn ziatoras_envoy_puts_a_declined_card_into_the_hand() {
    let s = envoy_hits(&GIRDER_GOONS);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &GIRDER_GOONS).is_some());
}

/// Ziatora's Envoy: a spell with mana value greater than the damage dealt
/// can't be cast; it goes to the hand.
#[test]
fn ziatoras_envoy_limits_the_mana_value_to_the_damage() {
    let s = envoy_hits(&SHIVAN_DRAGON);
    // Mana value 6 for 5 damage: not offered (rule 601.3), so it goes to
    // the hand at once.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
}

/// Ziatora's Envoy: a land on top may be played (as the land play).
#[test]
fn ziatoras_envoy_plays_a_land_from_the_top() {
    let s = envoy_hits(&FOREST);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.player(P0).hand.is_empty());
    // Declined, the land goes to the hand.
    let s = envoy_hits(&FOREST);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ziatora's Envoy: blitz {2}{B}{R}{G}.
#[test]
fn ziatoras_envoy_blitzes() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[ZIATORAS_ENVOY])
        .build();
    let lands: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &SWAMP)
        .into_iter()
        .chain(s.find_all_on_battlefield(P0, &MOUNTAIN))
        .chain(s.find_all_on_battlefield(P0, &FOREST))
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZIATORAS_ENVOY,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Blitz),
            ..Payment::tap(&lands)
        },
    ));
    let envoy = s.find_on_battlefield(P0, &ZIATORAS_ENVOY).unwrap();
    assert!(s.has_keyword(envoy, Keyword::Haste));
    assert!(s.has_keyword(envoy, Keyword::Trample));
}

/// A Treasure token for P0.
fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

/// Mana from `source`'s first ability, of `mana` when it chooses.
fn from(source: ObjectId, mana: Option<ManaType>) -> ManaSource {
    ManaSource::new(source, 0, mana)
}

/// Jetmir's Fixer: with mana from a Treasure spent to activate it, a +1/+1
/// counter instead of +1/+1 until end of turn.
#[test]
fn jetmirs_fixer_gets_a_counter_with_treasure_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[JETMIRS_FIXER, MOUNTAIN, FOREST])
        .permanent(P0, treasure())
        .build();
    let fixer = s.find_on_battlefield(P0, &JETMIRS_FIXER).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ability = ability_index(&s, fixer, "If mana from a Treasure");

    let paid = Payment {
        mana_sources: vec![from(mountain, None), from(treasure, Some(ManaType::Green))],
        ..Payment::default()
    };
    let s1 = resolve_top(&activate(&s, P0, fixer, ability, vec![], paid).unwrap());
    assert_eq!(
        s1.object(fixer)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s1.power(fixer), Some(3), "the counter, not the pump");

    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            fixer,
            ability,
            vec![],
            Payment::tap(&[mountain, forest]),
        )
        .unwrap(),
    );
    assert_eq!(
        s2.object(fixer)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(s2.power(fixer), Some(3), "+1/+1 until end of turn");
}

/// Security Rhox: {R}{G} rather than its mana cost, with Treasure mana only.
#[test]
fn security_rhox_is_cast_for_rg_from_treasures() {
    let s = Scenario::new()
        .hand(P0, &[SECURITY_RHOX])
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .build();
    let treasures: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .collect();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let alt = |sources: Vec<ManaSource>| Payment {
        mana_sources: sources,
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &SECURITY_RHOX,
        vec![],
        alt(vec![
            from(treasures[0], Some(ManaType::Red)),
            from(treasures[1], Some(ManaType::Green)),
        ]),
    ));
    assert!(s1.find_on_battlefield(P0, &SECURITY_RHOX).is_some());
    assert!(
        try_cast(
            &s,
            P0,
            &SECURITY_RHOX,
            vec![],
            alt(vec![from(mountain, None), from(forest, None)])
        )
        .is_err(),
        "lands' mana can't pay it this way"
    );
}

/// Ob Nixilis, the Adversary with casualty X paid: the copy (a token) isn't
/// legendary and has starting loyalty X.
#[test]
fn ob_nixilis_casualty_copy_has_loyalty_x() {
    let s = Scenario::new()
        .hand(P0, &[OB_NIXILIS_THE_ADVERSARY])
        .battlefield(P0, &[SERRA_ANGEL, SWAMP, MOUNTAIN, MOUNTAIN])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lands: Vec<ObjectId> = [SWAMP, MOUNTAIN]
        .iter()
        .flat_map(|c| s.find_all_on_battlefield(P0, c))
        .collect();
    let card = s.find_in_hand(P0, &OB_NIXILIS_THE_ADVERSARY).unwrap();
    let action = GameAction::cast(P0, card)
        .payment(Payment {
            additional: vec![AdditionalCost::Casualty(angel)],
            ..Payment::tap(&lands)
        })
        .x(4)
        .build();
    let s = apply(&s, action, &ApplyFlags::NONE).unwrap();
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&resolve_top(&s));
    let copy = s
        .find_on_battlefield(P0, &OB_NIXILIS_THE_ADVERSARY)
        .unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(!s.characteristics(copy).unwrap().is_legendary());
    assert_eq!(s.object(copy).unwrap().counter(&CounterKind::Loyalty), 4);
    let s = resolve_top(&s);
    let walkers = s.find_all_on_battlefield(P0, &OB_NIXILIS_THE_ADVERSARY);
    assert_eq!(walkers.len(), 2);
    let original = walkers.into_iter().find(|id| *id != copy).unwrap();
    assert_eq!(
        s.object(original).unwrap().counter(&CounterKind::Loyalty),
        3
    );
}

/// Ob Nixilis +1: each opponent loses 2 life unless they discard; with a
/// Devil, you gain 2 life.
#[test]
fn ob_nixilis_plus_one_drains_unless_they_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_THE_ADVERSARY])
        .hand(P1, &[BEAR_CUB])
        .build();
    let ob = s
        .find_on_battlefield(P0, &OB_NIXILIS_THE_ADVERSARY)
        .unwrap();
    let plus = ability_index(&s, ob, "+1: Each opponent");
    let s = resolve_top(&activate(&s, P0, ob, plus, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::Discard { optional: true, .. },
            ..
        })
    ));
    let kept = choose(&s, P1, vec![]);
    assert_eq!(kept.player(P1).life, 18);
    assert_eq!(kept.player(P0).life, 20, "no Demon or Devil");
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let discarded = choose(&s, P1, vec![cub]);
    assert_eq!(discarded.player(P1).life, 20);
    assert!(discarded.find_in_graveyard(P1, &BEAR_CUB).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_THE_ADVERSARY, FORGE_DEVIL])
        .build();
    let ob = s
        .find_on_battlefield(P0, &OB_NIXILIS_THE_ADVERSARY)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, ob, plus, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18, "no card to discard");
    assert_eq!(s.player(P0).life, 22, "a Devil");
}

/// Ob Nixilis −2 makes a Devil; −7: target player draws seven and loses 7.
#[test]
fn ob_nixilis_minus_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_THE_ADVERSARY])
        .counters(P0, &OB_NIXILIS_THE_ADVERSARY, CounterKind::Loyalty, 4)
        .library(P1, &[FOREST; 8])
        .build();
    let ob = s
        .find_on_battlefield(P0, &OB_NIXILIS_THE_ADVERSARY)
        .unwrap();
    let minus_two = ability_index(&s, ob, "−2: Create");
    let devil = resolve_top(&activate(&s, P0, ob, minus_two, vec![], Payment::default()).unwrap());
    assert!(devil.find_on_battlefield_named(P0, "Devil Token").is_some());
    let minus_seven = ability_index(&s, ob, "−7: Target player");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ob,
            minus_seven,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).hand.len(), 7);
    assert_eq!(s.player(P1).life, 13);
}

/// Jinnie Fay, Jetmir's Second: tokens P0 would create may become that many
/// 2/2 green Cats with haste or 3/1 green Dogs with vigilance; an
/// opponent's tokens aren't affected.
#[test]
fn jinnie_fay_replaces_your_tokens_with_cats_or_dogs() {
    let s = Scenario::new()
        .battlefield(P0, &[JINNIE_FAY_JETMIRS_SECOND])
        .hand(P0, &[RAISE_THE_ALARM])
        .hand(P1, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let cats = option(&s2, P0, 1);
    let cat = cats
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert_eq!(cats.power(cat), Some(2));
    assert_eq!(cats.toughness(cat), Some(2));
    assert!(cats.has_keyword(cat, Keyword::Haste));
    let dogs = option(&s2, P0, 2);
    let dog = dogs
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert_eq!(dogs.power(dog), Some(3));
    assert!(dogs.has_keyword(dog, Keyword::Vigilance));
    // An opponent's tokens: no question, Soldiers.
    let mut theirs = s.clone();
    theirs.priority = Some(P1);
    let alarm = theirs.find_in_hand(P1, &RAISE_THE_ALARM).unwrap();
    let theirs = resolve_top(&cast_from(&theirs, P1, alarm, vec![], Payment::from_pool()).unwrap());
    assert!(theirs.pending.is_none());
    assert_eq!(
        theirs
            .permanents()
            .filter(|o| o.card.is_token && o.card.name == "Soldier Token")
            .count(),
        2
    );
}

/// Exotic Pets: two unblockable Fish, then one counter of each kind among
/// P0's creatures on either Fish, P0 choosing which for each kind.
#[test]
fn exotic_pets_puts_a_counter_of_each_kind_on_the_fish() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::shield(), 1)
        .counters(P1, &SAVANNAH_LIONS, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[EXOTIC_PETS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &EXOTIC_PETS, vec![], Payment::from_pool()));
    let fish: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Fish Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(fish.len(), 2);
    // One choice per kind: +1/+1, then shield (the opponent's -1/-1 isn't
    // among P0's creatures).
    let prompt = mtg_engine::queries::pending_description(&s).unwrap().text;
    assert!(prompt.contains("+1/+1 counter"), "{prompt}");
    let s = choose(&s, P0, vec![fish[0]]);
    let s = choose(&s, P0, vec![fish[0]]);
    assert!(s.pending.is_none());
    let f = s.object(fish[0]).unwrap();
    assert_eq!(f.counter(&CounterKind::PlusOnePlusOne), 1);
    assert_eq!(f.counter(&CounterKind::shield()), 1);
    assert_eq!(f.counter(&CounterKind::MinusOneMinusOne), 0);
    assert!(
        s.object(fish[1])
            .unwrap()
            .counters
            .values()
            .all(|n| *n == 0)
    );
    assert!(s.cant_be_blocked(fish[1]));
}

/// Index of `source`'s first ability matching `is`.
fn ability_where(s: &GameState, source: ObjectId, is: impl Fn(&Ability) -> bool) -> usize {
    s.abilities_of(source)
        .iter()
        .position(is)
        .expect("no such ability")
}

/// Number of Treasure tokens `player` controls.
fn treasures(s: &GameState, player: PlayerId) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .count()
}

/// Aven Heartstabber: +2/+2 and deathtouch only with five different mana
/// values among the cards in your graveyard.
#[test]
fn aven_heartstabber_needs_five_mana_values() {
    let with = |gy: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[AVEN_HEARTSTABBER])
            .graveyard(P0, gy)
            .build();
        let id = s.find_on_battlefield(P0, &AVEN_HEARTSTABBER).unwrap();
        (s, id)
    };
    // Mana values 0, 1, 1, 2, 3: only four different ones.
    let (s, id) = with(&[SWAMP, LIGHTNING_BOLT, SHOCK, GRIZZLY_BEARS, DIVINATION]);
    assert_eq!(s.power(id), Some(1));
    assert!(!s.has_keyword(id, Keyword::Deathtouch));
    assert!(s.has_keyword(id, Keyword::Flying));
    // 0, 1, 2, 3, 5.
    let (s, id) = with(&[
        SWAMP,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        DIVINATION,
        SERRA_ANGEL,
    ]);
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
}

/// Aven Heartstabber: when it dies, mill two, then draw.
#[test]
fn aven_heartstabber_mills_two_then_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_HEARTSTABBER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 4)
        .build();
    let id = s.find_on_battlefield(P0, &AVEN_HEARTSTABBER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &AVEN_HEARTSTABBER).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // The Bolt, the Heartstabber and the two milled cards.
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Black Market Tycoon: 2 damage to you for each Treasure at your upkeep.
#[test]
fn black_market_tycoon_hurts_you_for_each_treasure() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[BLACK_MARKET_TYCOON])
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 16, "two of your Treasures, not theirs");
    assert_eq!(s.player(P1).life, 20);
}

/// Black Market Tycoon: no Treasures, no damage; "{T}: Create a Treasure".
#[test]
fn black_market_tycoon_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_MARKET_TYCOON])
        .build();
    let id = s.find_on_battlefield(P0, &BLACK_MARKET_TYCOON).unwrap();
    let ability = ability_index(&s, id, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, id, ability, vec![], Payment::default()).unwrap());
    assert_eq!(treasures(&s, P0), 1);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.player(P0).life, 20);
}

/// Body Dropper: sacrificing another creature (as its own cost, say) gives
/// it a +1/+1 counter and menace until end of turn; it can't sacrifice
/// itself.
#[test]
fn body_dropper_grows_and_gains_menace_on_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BODY_DROPPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let dropper = s.find_on_battlefield(P0, &BODY_DROPPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ability = ability_index(&s, dropper, "gains menace");
    let pay = |victim: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, dropper, ability, vec![], pay(dropper)).is_err());
    let s = activate(&s, P0, dropper, ability, vec![], pay(bears)).unwrap();
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The counter trigger is above the ability.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.object(dropper)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.has_keyword(dropper, Keyword::Menace));
}

/// Brazen Upstart: when it dies, look at the top five, may take a creature
/// card, the rest go to the bottom.
#[test]
fn brazen_upstart_digs_for_a_creature_when_it_dies() {
    for take in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BRAZEN_UPSTART])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(
                P0,
                &[
                    SWAMP,
                    GRIZZLY_BEARS,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    ISLAND,
                    SERRA_ANGEL,
                ],
            )
            .build();
        let id = s.find_on_battlefield(P0, &BRAZEN_UPSTART).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).expect("among the top five");
        let s = choose(&s, P0, if take { vec![bears] } else { vec![] });
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), take);
        let cards = if take { 6 } else { 7 };
        assert_eq!(s.player(P0).library.len(), cards);
        // The rest went below the Island and Serra Angel that were sixth
        // and seventh.
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
        assert_eq!(s.player(P0).library[..2], [island, angel]);
    }
}

/// Brokers Ascendancy: at your end step, a +1/+1 counter on each creature
/// you control and a loyalty counter on each planeswalker you control.
#[test]
fn brokers_ascendancy_adds_counters_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BROKERS_ASCENDANCY, GRIZZLY_BEARS])
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = through_end_step(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 4);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(theirs)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Brokers Charm, mode 1: +1/+0, then it deals damage equal to its power to
/// a creature or planeswalker an opponent controls.
#[test]
fn brokers_charm_pumps_and_bites() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[BROKERS_CHARM])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // The second target must be an opponent's: not my own creature.
    let bad = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &BROKERS_CHARM).unwrap(),
        vec![Target::Object(mine), Target::Object(mine)],
        Payment::from_pool(),
    );
    assert!(bad.is_err());
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BROKERS_CHARM,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.power(mine), Some(3));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "3 damage"
    );
}

/// Brokers Charm, modes 2 and 3: destroy an enchantment; draw two cards.
#[test]
fn brokers_charm_destroys_an_enchantment_or_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .hand(P0, &[BROKERS_CHARM])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 3)
        .build();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let destroyed = resolve_top(&cast_mode(
        &s,
        P0,
        &BROKERS_CHARM,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroyed.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    let drawn = resolve_top(&cast_mode(
        &s,
        P0,
        &BROKERS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(drawn.player(P0).hand.len(), 2);
}

/// Cabaretti Ascendancy: a creature on top may be taken; if not taken, it
/// may go to the bottom. A noncreature card on top may go to the bottom.
#[test]
fn cabaretti_ascendancy_looks_at_the_top_card() {
    let upkeep = |top: &OracleId| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .battlefield(P0, &[CABARETTI_ASCENDANCY])
            .library(P0, &[top.clone(), SWAMP, FOREST])
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
        resolve_top(&s)
    };
    // Taking the creature.
    let s = upkeep(&GRIZZLY_BEARS);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
    // Not taking it: it may go to the bottom, or stay.
    let s = upkeep(&GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![]);
    let bottom = option(&s, P0, 1);
    assert!(bottom.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        bottom.player(P0).library.last().copied(),
        find_in_library(&bottom, P0, &GRIZZLY_BEARS)
    );
    let stay = option(&s, P0, 0);
    assert_eq!(
        stay.player(P0).library.first().copied(),
        find_in_library(&stay, P0, &GRIZZLY_BEARS)
    );
    // A land on top can't be taken, but may go to the bottom.
    let s = upkeep(&ISLAND);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let bottom = option(&s, P0, 1);
    assert!(bottom.find_in_hand(P0, &ISLAND).is_none());
    assert_eq!(
        bottom.player(P0).library.last().copied(),
        find_in_library(&bottom, P0, &ISLAND)
    );
}

/// Cabaretti Charm, mode 1: damage equal to the number of creatures you
/// control.
#[test]
fn cabaretti_charm_damages_for_each_creature() {
    for (mine, dies) in [
        (&[GRIZZLY_BEARS][..], false),
        (&[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL][..], true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CABARETTI_CHARM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let victim = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &CABARETTI_CHARM,
            vec![Target::Object(victim)],
            Payment::from_pool(),
            Some(0),
        ));
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), dies);
    }
}

/// Cabaretti Charm, modes 2 and 3: +1/+1 and trample for your creatures
/// only; two Citizen tokens.
#[test]
fn cabaretti_charm_pumps_the_team_or_makes_citizens() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CABARETTI_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pumped = resolve_top(&cast_mode(
        &s,
        P0,
        &CABARETTI_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(pumped.power(mine), Some(3));
    assert!(pumped.has_keyword(mine, Keyword::Trample));
    assert_eq!(pumped.power(theirs), Some(2));
    let tokens = resolve_top(&cast_mode(
        &s,
        P0,
        &CABARETTI_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(
        tokens
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| tokens.object(*id).unwrap().card.name == "Citizen Token")
            .count(),
        2
    );
}

/// Celestial Regulator: taps the target creature; with a creature that has
/// a counter on it, that creature doesn't untap during its controller's next
/// untap step.
#[test]
fn celestial_regulator_keeps_the_creature_tapped_with_a_counter() {
    for (counter, stays_tapped) in [(true, true), (false, false)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CELESTIAL_REGULATOR])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Green, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if counter {
            sc = sc.counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CELESTIAL_REGULATOR,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = resolve_top(&s);
        assert!(s.object(angel).unwrap().tapped);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        assert_eq!(s.object(angel).unwrap().tapped, stays_tapped, "{counter}");
    }
}

/// Ceremonial Groundbreaker: +2/+1 and trample; Equip Citizen {1} only
/// reaches Citizens, plain Equip {3} any creature.
#[test]
fn ceremonial_groundbreaker_equips_citizens_cheaply() {
    let citizen = cards::token(&cards::token_ids::CITIZEN_1_1_WHITE_GREEN).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[CEREMONIAL_GROUNDBREAKER, GRIZZLY_BEARS])
        .permanent(P0, citizen)
        .mana(P0, ManaType::Green, 4)
        .build();
    let gear = s
        .find_on_battlefield(P0, &CEREMONIAL_GROUNDBREAKER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let citizen = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    let quality = ability_where(&s, gear, |a| matches!(a, Ability::EquipQuality { .. }));
    let plain = ability_where(&s, gear, |a| matches!(a, Ability::Equip(_)));
    // {1} for the Citizen, but not for the Bears.
    assert!(
        activate(
            &s,
            P0,
            gear,
            quality,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            gear,
            quality,
            vec![Target::Object(citizen)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s1.power(citizen), Some(3));
    assert_eq!(s1.toughness(citizen), Some(2));
    assert!(s1.has_keyword(citizen, Keyword::Trample));
    assert_eq!(s1.player(P0).mana_pool.total(), 3);
    // {3} for the Bears.
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            gear,
            plain,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s2.power(bears), Some(4));
    assert_eq!(s2.player(P0).mana_pool.total(), 1);
}

/// Civil Servant: attacking, it may tap another untapped Citizen to get
/// +1/+0 and lifelink until end of turn.
#[test]
fn civil_servant_taps_a_citizen_for_lifelink() {
    let citizen = || cards::token(&cards::token_ids::CITIZEN_1_1_WHITE_GREEN).unwrap();
    let base = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CIVIL_SERVANT])
            .permanent(P0, citizen())
    };
    let s = base().build();
    let servant = s.find_on_battlefield(P0, &CIVIL_SERVANT).unwrap();
    let token = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    let s = resolve_top(&attack(&s, P0, &[servant], P1));
    // "You may": answer yes.
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![token])
    } else {
        s
    };
    assert!(s.object(token).unwrap().tapped);
    assert_eq!(s.power(servant), Some(3));
    assert!(s.has_keyword(servant, Keyword::Lifelink));

    // Declined.
    let s = base().build();
    let servant = s.find_on_battlefield(P0, &CIVIL_SERVANT).unwrap();
    let token = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    let s = resolve_top(&attack(&s, P0, &[servant], P1));
    let s = option(&s, P0, 0);
    assert!(!s.object(token).unwrap().tapped);
    assert_eq!(s.power(servant), Some(2));
    assert!(!s.has_keyword(servant, Keyword::Lifelink));

    // No other untapped Citizen: nothing to tap, nothing happens.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CIVIL_SERVANT, GRIZZLY_BEARS])
        .build();
    let servant = s.find_on_battlefield(P0, &CIVIL_SERVANT).unwrap();
    let s = attack(&s, P0, &[servant], P1);
    assert!(s.pending.is_none());
    assert_eq!(s.power(servant), Some(2));
}

/// Resolves everything on the stack (stopping at a decision).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Cormela: {1}, {T}: Add {U}{B}{R}, spent only on instants and sorceries.
#[test]
fn cormela_mana_pays_only_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[CORMELA_GLAMOUR_THIEF, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, AVEN_HEARTSTABBER])
        .build();
    let cormela = s.find_on_battlefield(P0, &CORMELA_GLAMOUR_THIEF).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let ability = ability_where(
        &s,
        cormela,
        |a| matches!(a, Ability::Activated(a) if a.mana_ability),
    );
    let s = activate(&s, P0, cormela, ability, vec![], Payment::tap(&[mountain])).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Blue), 1);
    assert_eq!(pool.get(ManaType::Black), 1);
    assert_eq!(pool.get(ManaType::Red), 1);
    assert!(
        try_cast(&s, P0, &AVEN_HEARTSTABBER, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Cormela: when it dies, return up to one instant or sorcery card from
/// your graveyard to your hand.
#[test]
fn cormela_returns_an_instant_or_sorcery_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CORMELA_GLAMOUR_THIEF])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let cormela = s.find_on_battlefield(P0, &CORMELA_GLAMOUR_THIEF).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(cormela)],
        Payment::from_pool(),
    ));
    // A creature card isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Corpse Appraiser: exile a creature card from a graveyard; if you did,
/// look at the top three, one to your hand and the rest to the graveyard.
#[test]
fn corpse_appraiser_exiles_a_creature_card_then_digs() {
    let base = || {
        Scenario::new()
            .hand(P0, &[CORPSE_APPRAISER])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .library(P0, &[SWAMP, SERRA_ANGEL, ISLAND, FOREST])
    };
    let s = base().build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORPSE_APPRAISER,
        vec![],
        Payment::from_pool(),
    ));
    // Only a creature card can be exiled.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bolt)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
    );
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1);

    // No card exiled, no digging.
    let s = base().build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORPSE_APPRAISER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![]);
    let s = resolve_all(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(s.player(P0).hand.is_empty());
}

/// Crew Captain: haste, and indestructible only the turn it entered.
#[test]
fn crew_captain_is_indestructible_the_turn_it_entered() {
    let s = Scenario::new()
        .hand(P0, &[CREW_CAPTAIN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &CREW_CAPTAIN, vec![], Payment::from_pool()));
    let captain = s.find_on_battlefield(P0, &CREW_CAPTAIN).unwrap();
    assert!(s.has_keyword(captain, Keyword::Haste));
    assert!(s.has_keyword(captain, Keyword::Indestructible));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.has_keyword(captain, Keyword::Haste));
    assert!(!s.has_keyword(captain, Keyword::Indestructible));
}

/// Darling of the Masses: other Citizens get +1/+0; attacking makes a
/// Citizen.
#[test]
fn darling_of_the_masses_pumps_citizens_and_makes_one_on_attack() {
    let citizen = cards::token(&cards::token_ids::CITIZEN_1_1_WHITE_GREEN).unwrap();
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DARLING_OF_THE_MASSES, GRIZZLY_BEARS])
        .permanent(P0, citizen.clone())
        .permanent(P1, citizen)
        .build();
    let darling = s.find_on_battlefield(P0, &DARLING_OF_THE_MASSES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Citizen Token").unwrap();
    assert_eq!(s.power(mine), Some(2));
    assert_eq!(s.power(theirs), Some(1), "only yours");
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(darling), Some(2), "not itself");
    let s = resolve_top(&attack(&s, P0, &[darling], P1));
    assert_eq!(
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Citizen Token")
            .count(),
        2
    );
}

/// Disciplined Duelist: enters with a shield counter, which a damage
/// spell uses up instead.
#[test]
fn disciplined_duelist_enters_with_a_shield_counter() {
    let s = Scenario::new()
        .hand(P0, &[DISCIPLINED_DUELIST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCIPLINED_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    let duelist = s.find_on_battlefield(P0, &DISCIPLINED_DUELIST).unwrap();
    assert!(s.has_keyword(duelist, Keyword::DoubleStrike));
    assert_eq!(
        s.object(duelist).unwrap().counter(&CounterKind::shield()),
        1
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(duelist)],
        Payment::from_pool(),
    ));
    let o = s.object(duelist).unwrap();
    assert_eq!(o.counter(&CounterKind::shield()), 0);
    assert_eq!(o.damage, 0);
}

/// Endless Detour: a nonland permanent, a card in a graveyard or a spell
/// goes to the top or bottom of its owner's library, the owner's choice.
#[test]
fn endless_detour_tucks_permanents_cards_and_spells() {
    let base = || {
        Scenario::new()
            .hand(P0, &[ENDLESS_DETOUR, LIGHTNING_BOLT])
            .battlefield(P1, &[SERRA_ANGEL, ISLAND])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P1, 3)
            .unknown_library(P0, 3)
    };
    let s = base().build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ENDLESS_DETOUR,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "no lands"
    );
    // A permanent: its owner chooses the top.
    let t = cast(
        &s,
        P0,
        &ENDLESS_DETOUR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let t = option(&resolve_top(&t), P1, 0);
    assert!(t.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(find_in_library(&t, P1, &SERRA_ANGEL).is_some());
    assert_eq!(
        t.player(P1).library[0],
        find_in_library(&t, P1, &SERRA_ANGEL).unwrap()
    );
    // A card in a graveyard, to the bottom.
    let g = cast(
        &s,
        P0,
        &ENDLESS_DETOUR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let g = option(&resolve_top(&g), P1, 1);
    assert!(g.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        g.player(P1).library.last().copied(),
        find_in_library(&g, P1, &GRIZZLY_BEARS)
    );
    // A spell: Lightning Bolt on the stack goes to its owner's library and
    // never resolves.
    let b = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&b, 0);
    let b = cast(
        &b,
        P0,
        &ENDLESS_DETOUR,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let b = option(&resolve_top(&b), P0, 0);
    assert!(find_in_library(&b, P0, &LIGHTNING_BOLT).is_some());
    let b = resolve_all(&b);
    assert_eq!(b.player(P1).life, 20);
}

/// Falco Spara: enters with a shield counter; you may cast the top card of
/// your library by removing a counter from a creature you control.
#[test]
fn falco_spara_casts_from_the_top_by_removing_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FALCO_SPARA_PACTWEAVER])
        .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALCO_SPARA_PACTWEAVER,
        vec![],
        Payment::from_pool(),
    ));
    let falco = s.find_on_battlefield(P0, &FALCO_SPARA_PACTWEAVER).unwrap();
    assert_eq!(s.object(falco).unwrap().counter(&CounterKind::shield()), 1);
    assert!(s.has_keyword(falco, Keyword::Flying));
    assert!(s.has_keyword(falco, Keyword::Trample));
    let top = s.player(P0).library[0];
    let second = s.player(P0).library[1];
    // The counter is a required additional cost.
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            falco,
            CounterKind::shield(),
            1,
        )])],
        ..Payment::from_pool()
    };
    // Only the top card.
    assert!(cast_from(&s, P0, second, vec![], pay.clone()).is_err());
    let s = resolve_top(&cast_from(&s, P0, top, vec![], pay).unwrap());
    assert_eq!(s.object(falco).unwrap().counter(&CounterKind::shield()), 0);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
}

/// Fatal Grudge: sacrifice a nonland permanent; each opponent sacrifices a
/// permanent of their choice sharing a card type with it; draw a card.
#[test]
fn fatal_grudge_makes_opponents_sacrifice_a_matching_permanent() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_GRUDGE])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, GLORIOUS_ANTHEM, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let pay = |victim: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &FATAL_GRUDGE, vec![], pay(forest)).is_err(),
        "a nonland permanent"
    );
    let s = resolve_top(&cast(&s, P0, &FATAL_GRUDGE, vec![], pay(bears)));
    // The opponent picks which creature.
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "draw a card");
}

/// Fatal Grudge, copied: the copy uses the characteristics of the
/// permanent sacrificed for the original.
#[test]
fn fatal_grudge_copy_uses_the_original_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_GRUDGE, REVERBERATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, GLORIOUS_ANTHEM])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &FATAL_GRUDGE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    );
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &REVERBERATE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    // The copy resolves first: a creature of the opponent's choice.
    let s = resolve_top(&resolve_top(&s));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Fatal Grudge: with no matching permanent the opponent sacrifices
/// nothing, and you still draw.
#[test]
fn fatal_grudge_with_no_matching_permanent() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_GRUDGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GLORIOUS_ANTHEM, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FATAL_GRUDGE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Fleetfoot Dancer: trample, lifelink and haste.
#[test]
fn fleetfoot_dancer_has_its_keywords() {
    let s = Scenario::new().battlefield(P0, &[FLEETFOOT_DANCER]).build();
    let id = s.find_on_battlefield(P0, &FLEETFOOT_DANCER).unwrap();
    for k in [Keyword::Trample, Keyword::Lifelink, Keyword::Haste] {
        assert!(s.has_keyword(id, k));
    }
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Forge Boss: 2 damage to each opponent when you sacrifice other
/// creatures, once each turn; not for itself.
#[test]
fn forge_boss_triggers_once_each_turn_on_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FORGE_BOSS, BODY_DROPPER, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let boss = s.find_on_battlefield(P0, &FORGE_BOSS).unwrap();
    let dropper = s.find_on_battlefield(P0, &BODY_DROPPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ability = ability_index(&s, dropper, "gains menace");
    let sac = |s: &GameState, victim: ObjectId| {
        resolve_all(
            &activate(
                s,
                P0,
                dropper,
                ability,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(victim)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        )
    };
    let s1 = sac(&s, bears);
    assert_eq!(s1.player(P1).life, 18);
    assert_eq!(s1.player(P0).life, 20);
    let s2 = sac(&s1, cub);
    assert_eq!(s2.player(P1).life, 18, "only once each turn");
    // Sacrificing the Boss itself isn't "another creature".
    let s3 = sac(&s, boss);
    assert_eq!(s3.player(P1).life, 20);
}

/// Glamorous Outlaw: when it enters, 2 damage to each opponent and scry 2.
#[test]
fn glamorous_outlaw_pings_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[GLAMOROUS_OUTLAW])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLAMOROUS_OUTLAW,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Glamorous Outlaw: exiled from your hand for {2}, a land taps for U, B
/// or R until the card is cast; the card can be cast from exile.
#[test]
fn glamorous_outlaw_exiled_from_hand_gives_a_land_mana() {
    let s = Scenario::new()
        .hand(P0, &[GLAMOROUS_OUTLAW])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let card = s.find_in_hand(P0, &GLAMOROUS_OUTLAW).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ability = ability_index(&s, card, "Exile this card from your hand");
    let s = activate(
        &s,
        P0,
        card,
        ability,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let exiled_card = exiled(&s, &GLAMOROUS_OUTLAW);
    let s = resolve_top(&s);
    let tap = s
        .abilities_of(forest)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    for color in [ManaType::Blue, ManaType::Black, ManaType::Red] {
        let tapped = activate_for_mana(&s, P0, forest, tap, Payment::default(), color).unwrap();
        assert_eq!(tapped.player(P0).mana_pool.get(color), 1);
    }
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = cast_from(&s, P0, exiled_card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.abilities_of(forest).len(),
        1,
        "the land loses the ability once the card is cast"
    );
}

/// Hostile Takeover: one creature becomes 1/1, another 4/4, then 3 damage
/// to each creature.
#[test]
fn hostile_takeover_resizes_two_creatures_then_deals_damage() {
    let s = Scenario::new()
        .hand(P0, &[HOSTILE_TAKEOVER])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // The second target is another creature.
    assert!(
        try_cast(
            &s,
            P0,
            &HOSTILE_TAKEOVER,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_TAKEOVER,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &SERRA_ANGEL).is_none(), "1/1");
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(t.power(bears), Some(4));
    assert_eq!(t.object(bears).unwrap().damage, 3);
    assert!(t.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // No targets at all: just the damage.
    let t = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_TAKEOVER,
        vec![Target::Unchosen, Target::Unchosen],
        Payment::from_pool(),
    ));
    let angel = t.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(t.object(angel).unwrap().damage, 3);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Incandescent Aria: 3 damage to each nontoken creature.
#[test]
fn incandescent_aria_spares_tokens() {
    let citizen = cards::token(&cards::token_ids::CITIZEN_1_1_WHITE_GREEN).unwrap();
    let s = Scenario::new()
        .hand(P0, &[INCANDESCENT_ARIA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .permanent(P1, citizen)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCANDESCENT_ARIA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let token = s.find_on_battlefield_named(P1, "Citizen Token").unwrap();
    assert_eq!(s.object(token).unwrap().damage, 0);
}

/// Jetmir, Nexus of Revels: its three tiers at three, six and nine
/// creatures.
#[test]
fn jetmir_scales_with_the_number_of_creatures() {
    let board = |n: usize| {
        let mut cards = vec![JETMIR_NEXUS_OF_REVELS];
        cards.extend(vec![GRIZZLY_BEARS; n - 1]);
        Scenario::new()
            .battlefield(P0, &cards)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let check = |n: usize, bonus: i32, vigilance: bool, trample: bool, double: bool| {
        let s = board(n);
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(s.power(bears), Some(2 + bonus), "{n} creatures");
        assert_eq!(s.has_keyword(bears, Keyword::Vigilance), vigilance, "{n}");
        assert_eq!(s.has_keyword(bears, Keyword::Trample), trample, "{n}");
        assert_eq!(s.has_keyword(bears, Keyword::DoubleStrike), double, "{n}");
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert_eq!(s.power(theirs), Some(2));
        assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    };
    check(2, 0, false, false, false);
    check(3, 1, true, false, false);
    check(6, 2, true, true, false);
    check(9, 3, true, true, true);
    let s = board(3);
    let jetmir = s.find_on_battlefield(P0, &JETMIR_NEXUS_OF_REVELS).unwrap();
    assert_eq!(s.power(jetmir), Some(6), "it gets the bonus too");
}

/// Lord Xander: when it enters, an opponent discards half their hand,
/// rounded down.
#[test]
fn lord_xander_makes_an_opponent_discard_half_their_hand() {
    let s = Scenario::new()
        .hand(P0, &[LORD_XANDER_THE_COLLECTOR])
        .unknown_hand(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORD_XANDER_THE_COLLECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0]]);
    assert_eq!(s.player(P1).hand.len(), 2, "half of 3, rounded down");
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Lord Xander: attacking, the defending player mills half their library,
/// rounded down.
#[test]
fn lord_xander_mills_half_the_defenders_library_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LORD_XANDER_THE_COLLECTOR])
        .unknown_library(P1, 7)
        .unknown_library(P0, 7)
        .build();
    let xander = s
        .find_on_battlefield(P0, &LORD_XANDER_THE_COLLECTOR)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[xander], P1));
    assert_eq!(s.player(P1).library.len(), 4);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 7);
}

/// Lord Xander: when it dies, target opponent sacrifices half their
/// nonland permanents, rounded down.
#[test]
fn lord_xander_makes_an_opponent_sacrifice_half_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LORD_XANDER_THE_COLLECTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, GLORIOUS_ANTHEM, PLAINS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let xander = s
        .find_on_battlefield(P0, &LORD_XANDER_THE_COLLECTOR)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(xander)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P1, &PLAINS).is_some(),
        "lands aren't counted"
    );
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
}

/// Maestros Ascendancy: once each of your turns, cast an instant or sorcery
/// from your graveyard by sacrificing a creature; it's exiled after.
#[test]
fn maestros_ascendancy_casts_from_the_graveyard_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MAESTROS_ASCENDANCY, GRIZZLY_BEARS, BEAR_CUB])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let sac = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(c)],
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "the sacrifice is required"
    );
    let s1 = cast_from(&s, P0, bolt, vec![Target::Player(P1)], sac(bears)).unwrap();
    assert!(s1.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Already used this turn.
    assert!(cast_from(&s1, P0, shock, vec![Target::Player(P1)], sac(cub)).is_err());
    let s1 = resolve_top(&s1);
    assert_eq!(s1.player(P1).life, 17);
    assert!(s1.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(
        s1.exile
            .iter()
            .any(|id| s1.object(*id).unwrap().card.oracle_id.as_ref() == Some(&LIGHTNING_BOLT)),
        "exiled instead of the graveyard"
    );
    assert!(cast_from(&s1, P0, shock, vec![Target::Player(P1)], sac(cub)).is_err());
}

/// Maestros Ascendancy works only during your turn.
#[test]
fn maestros_ascendancy_does_nothing_on_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAESTROS_ASCENDANCY, GRIZZLY_BEARS])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = s;
    s.priority = Some(P0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Maestros Charm: three modes.
#[test]
fn maestros_charm_modes() {
    let base = || {
        Scenario::new()
            .hand(P0, &[MAESTROS_CHARM])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .library(P0, &[SWAMP, FOREST, ISLAND, PLAINS, MOUNTAIN, SHOCK])
    };
    // Look at five, one to the hand, the rest to the graveyard.
    let s = base().build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MAESTROS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 5, "four milled and the Charm");
    assert_eq!(s.player(P0).library.len(), 1, "the sixth card is untouched");
    // Drain 3.
    let s = base().build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MAESTROS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    // 5 damage to a creature or planeswalker, not a player.
    let s = base().build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MAESTROS_CHARM,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MAESTROS_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- The hand ability of the three-colour creatures ------------------------

/// "{2}, Exile this card from your hand: Target land gains "{T}: Add {A},
/// {B}, or {C}" until this card is cast from exile. You may cast this card
/// for as long as it remains exiled." The land taps for each of the three
/// colours, the card can be cast from exile, and casting it ends the effect.
fn check_hand_land_ability(card: OracleId, colors: [ManaType; 3]) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&card))
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hand_card = s.find_in_hand(P0, &card).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, hand_card, "Exile this card from your hand");
    // Not from the battlefield or anywhere but the hand: it's a hand ability
    // (the cost exiles the card), so it activates here.
    let s = activate(
        &s,
        P0,
        hand_card,
        index,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let in_exile = exiled(&s, &card);
    let s = resolve_top(&s);
    // The Forest's own mana ability, then the gained one.
    assert_eq!(s.characteristics(forest).unwrap().abilities.len(), 2);
    assert_eq!(s.mana_choices(forest, 1), colors.to_vec());
    for color in colors {
        let tapped = activate_for_mana(&s, P0, forest, 1, Payment::default(), color).unwrap();
        assert_eq!(tapped.player(P0).mana_pool.get(color), 1);
    }
    // It may be cast from exile; casting it ends the gained ability.
    let rich = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 3)
        .add_to(&s);
    let cast_state = cast_from(&rich, P0, in_exile, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        cast_state.characteristics(forest).unwrap().abilities.len(),
        1
    );
}

/// Masked Bandits: black, red or green mana from the land.
#[test]
fn masked_bandits_gives_a_land_black_red_or_green() {
    check_hand_land_ability(
        MASKED_BANDITS,
        [ManaType::Black, ManaType::Red, ManaType::Green],
    );
}

/// Rakish Revelers: red, green or white mana from the land.
#[test]
fn rakish_revelers_gives_a_land_red_green_or_white() {
    check_hand_land_ability(
        RAKISH_REVELERS,
        [ManaType::Red, ManaType::Green, ManaType::White],
    );
}

/// Shattered Seraph: white, blue or black mana from the land.
#[test]
fn shattered_seraph_gives_a_land_white_blue_or_black() {
    check_hand_land_ability(
        SHATTERED_SERAPH,
        [ManaType::White, ManaType::Blue, ManaType::Black],
    );
}

/// Spara's Adjudicators: green, white or blue mana from the land.
#[test]
fn sparas_adjudicators_gives_a_land_green_white_or_blue() {
    check_hand_land_ability(
        SPARAS_ADJUDICATORS,
        [ManaType::Green, ManaType::White, ManaType::Blue],
    );
}

/// The hand ability works only from the hand.
#[test]
fn the_hand_ability_is_refused_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKED_BANDITS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bandits = s.find_on_battlefield(P0, &MASKED_BANDITS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, bandits, "Exile this card from your hand");
    assert!(
        activate(
            &s,
            P0,
            bandits,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Masked Bandits: 5/5 with vigilance and menace.
#[test]
fn masked_bandits_has_vigilance_and_menace() {
    let s = Scenario::new().battlefield(P0, &[MASKED_BANDITS]).build();
    let id = s.find_on_battlefield(P0, &MASKED_BANDITS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert!(s.has_keyword(id, Keyword::Menace));
}

/// Rakish Revelers: enters, creates a 1/1 green and white Citizen.
#[test]
fn rakish_revelers_creates_a_citizen() {
    let s = Scenario::new()
        .hand(P0, &[RAKISH_REVELERS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P0, &RAKISH_REVELERS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let citizens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Citizen Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(citizens.len(), 1);
    assert_eq!(
        (s.power(citizens[0]), s.toughness(citizens[0])),
        (Some(1), Some(1))
    );
    assert!(s.find_on_battlefield(P0, &RAKISH_REVELERS).is_some());
}

/// Shattered Seraph: enters, you gain 3 life; it has flying.
#[test]
fn shattered_seraph_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[SHATTERED_SERAPH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &SHATTERED_SERAPH, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    let id = s.find_on_battlefield(P0, &SHATTERED_SERAPH).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Spara's Adjudicators: the target creature an opponent controls can't
/// attack or block until P0's next turn; it can again on the turn after, and
/// the target must be an opponent's creature.
#[test]
fn sparas_adjudicators_stops_an_opposing_creature_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[SPARAS_ADJUDICATORS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[SWAMP; 4])
        .library(P1, &[SWAMP; 4])
        .build();
    let ours = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &SPARAS_ADJUDICATORS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Your own creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ours)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!((s.cant_attack(theirs) && s.cant_block(theirs)));
    // Through the opponent's turn it still can't; on P0's next turn it can.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!((s.cant_attack(theirs) && s.cant_block(theirs)));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(!(s.cant_attack(theirs) && s.cant_block(theirs)));
}

/// The Devil token P0 controls, if any.
fn devils(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == "Devil Token" && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Maestros Diabolist: with no Devil token, attacking creates a tapped and
/// attacking Devil; with one already, it doesn't (intervening "if").
#[test]
fn maestros_diabolist_creates_an_attacking_devil_only_without_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAESTROS_DIABOLIST])
        .build();
    let diabolist = s.find_on_battlefield(P0, &MAESTROS_DIABOLIST).unwrap();
    assert!(s.has_keyword(diabolist, Keyword::Deathtouch));
    assert!(s.has_keyword(diabolist, Keyword::Haste));
    let s = attack(&s, P0, &[diabolist], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let devil = devils(&s);
    assert_eq!(devil.len(), 1);
    assert!(s.object(devil[0]).unwrap().tapped);
    let attacking = s.objects_matching(&ObjectFilter::creature().attacking(), P0, None);
    assert!(attacking.contains(&devil[0]), "the Devil is attacking");
    assert_eq!(s.power(devil[0]), Some(1));

    // With a Devil token already, the ability doesn't trigger.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAESTROS_DIABOLIST])
        .permanent(
            P0,
            cards::token(&cards::token_ids::DEVIL).expect("the Devil token"),
        )
        .build();
    let diabolist = s.find_on_battlefield(P0, &MAESTROS_DIABOLIST).unwrap();
    let s = attack(&s, P0, &[diabolist], P1);
    assert!(s.stack.is_empty(), "no trigger with a Devil token");
    assert_eq!(devils(&s).len(), 1);
}

/// Maestros Diabolist: "if you don't control a Devil token" — an
/// opponent's Devil token doesn't stop the trigger.
#[test]
fn maestros_diabolist_ignores_an_opponents_devil() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAESTROS_DIABOLIST])
        .permanent(
            P1,
            cards::token(&cards::token_ids::DEVIL).expect("the Devil token"),
        )
        .build();
    let diabolist = s.find_on_battlefield(P0, &MAESTROS_DIABOLIST).unwrap();
    let s = attack(&s, P0, &[diabolist], P1);
    assert_eq!(s.stack.len(), 1, "it triggers");
    let s = resolve_top(&s);
    assert_eq!(devils(&s).len(), 1, "a Devil token is created for P0");
}

/// Mr. Orfeo, the Boulder: whenever you attack, double target creature's
/// power until end of turn (+X/+0, X its power), on any creature.
#[test]
fn mr_orfeo_doubles_a_creatures_power_when_you_attack() {
    for target_theirs in [false, true] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MR_ORFEO_THE_BOULDER, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let orfeo = s.find_on_battlefield(P0, &MR_ORFEO_THE_BOULDER).unwrap();
        let target = if target_theirs {
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap()
        } else {
            s.find_on_battlefield(P0, &BEAR_CUB).unwrap()
        };
        let before = s.power(target).unwrap();
        let s = attack(&s, P0, &[orfeo], P1);
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        let s = resolve_top(&s);
        assert_eq!(s.power(target), Some(before * 2));
        assert_eq!(s.toughness(target), Some(2));
    }
}

/// Metropolis Angel: attacking with a creature that has a counter draws a
/// card; attacking with creatures without counters doesn't.
#[test]
fn metropolis_angel_draws_when_a_creature_with_counters_attacks() {
    let position = |counters: bool| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[METROPOLIS_ANGEL, BEAR_CUB])
            .library(P0, &[FOREST; 3]);
        if counters {
            s = s.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
        }
        s.build()
    };
    let s = position(true);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack(&s, P0, &[cub], P1));
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // A creature without counters: no trigger.
    let s = position(false);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &METROPOLIS_ANGEL).unwrap();
    let s = attack(&s, P0, &[cub, angel], P1);
    assert!(s.stack.is_empty());
}

/// Nimble Larcenist: the opponent reveals their hand and you exile an
/// artifact, instant or sorcery card from it; nothing else.
#[test]
fn nimble_larcenist_exiles_an_artifact_instant_or_sorcery_from_their_hand() {
    let position = |hand: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[NIMBLE_LARCENIST])
            .hand(P1, hand)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = position(&[GIANT_GROWTH, SHOCK, GRIZZLY_BEARS, SWAMP]);
    let s = cast(&s, P0, &NIMBLE_LARCENIST, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    // Only the instants may be chosen, not the creature or the land.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice among the hand, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&SHOCK))
    );

    // Nothing to take: the hand is unchanged.
    let s = position(&[GRIZZLY_BEARS, SWAMP]);
    let s = cast(&s, P0, &NIMBLE_LARCENIST, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.exile.is_empty());
}

/// Obscura Ascendancy: a spell whose mana value is 1 plus the soul counters
/// puts a soul counter on it and makes a 2/2 flying Spirit; any other mana
/// value doesn't trigger.
#[test]
fn obscura_ascendancy_counts_up_with_each_spell() {
    let position = |souls: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[OBSCURA_ASCENDANCY])
            .hand(P0, &[OPT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Green, 2)
            .library(P0, &[FOREST; 3]);
        if souls > 0 {
            s = s.counters(
                P0,
                &OBSCURA_ASCENDANCY,
                CounterKind::Named("soul".into()),
                souls,
            );
        }
        s.build()
    };
    let souls = |s: &GameState| {
        let id = s.find_on_battlefield(P0, &OBSCURA_ASCENDANCY).unwrap();
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("soul".into()))
    };
    let spirits = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Spirit Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    // Mana value 1 with no counters: counter and Spirit.
    let s = cast(&position(0), P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(souls(&s), 1);
    let made = spirits(&s);
    assert_eq!(made.len(), 1);
    assert_eq!((s.power(made[0]), s.toughness(made[0])), (Some(2), Some(2)));
    assert!(s.has_keyword(made[0], Keyword::Flying));

    // Mana value 2 with no counters: not equal to 1, no trigger.
    let s = cast(
        &position(0),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);

    // Mana value 2 with one counter: it triggers.
    let s = cast(
        &position(1),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(souls(&s), 2);
    assert_eq!(spirits(&s).len(), 1);

    // Mana value 1 with one counter: 1 is not 1 plus 1.
    let s = cast(&position(1), P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Obscura Ascendancy: with five or more soul counters Spirits you control
/// get +3/+3 (not other creatures, not an opponent's Spirits).
#[test]
fn obscura_ascendancy_pumps_spirits_at_five_counters() {
    let position = |souls: u32| {
        Scenario::new()
            .battlefield(P0, &[OBSCURA_ASCENDANCY, BEAR_CUB])
            .permanent(
                P0,
                cards::token(&cards::token_ids::SPIRIT_2_2_WHITE_FLYING).unwrap(),
            )
            .permanent(
                P1,
                cards::token(&cards::token_ids::SPIRIT_2_2_WHITE_FLYING).unwrap(),
            )
            .counters(
                P0,
                &OBSCURA_ASCENDANCY,
                CounterKind::Named("soul".into()),
                souls,
            )
            .build()
    };
    let spirit_of = |s: &GameState, p: PlayerId| {
        s.permanents()
            .find(|o| o.card.name == "Spirit Token" && o.controller == p)
            .map(|o| o.id)
            .unwrap()
    };
    let s = position(4);
    assert_eq!(s.power(spirit_of(&s, P0)), Some(2));
    let s = position(5);
    assert_eq!(
        (s.power(spirit_of(&s, P0)), s.toughness(spirit_of(&s, P0))),
        (Some(5), Some(5))
    );
    assert_eq!(s.power(spirit_of(&s, P1)), Some(2));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(2));
}

/// Obscura Charm, first mode: returns a multicolored permanent card with
/// mana value 3 or less from your graveyard, tapped; a mono-coloured card or
/// one with mana value 4 isn't a legal target.
#[test]
fn obscura_charm_returns_a_multicolored_permanent_tapped() {
    let s = Scenario::new()
        .hand(P0, &[OBSCURA_CHARM])
        .graveyard(
            P0,
            &[PARK_HEIGHTS_PEGASUS, GRIZZLY_BEARS, OBSCURA_INTERCEPTOR],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let in_gy = |id: &OracleId| {
        s.player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|c| s.object(*c).unwrap().card.oracle_id.as_ref() == Some(id))
            .unwrap()
    };
    for bad in [in_gy(&GRIZZLY_BEARS), in_gy(&OBSCURA_INTERCEPTOR)] {
        assert!(
            try_cast_mode(&s, vec![Target::Object(bad)], 0).is_err(),
            "not a legal target"
        );
    }
    let pegasus = in_gy(&PARK_HEIGHTS_PEGASUS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OBSCURA_CHARM,
        vec![Target::Object(pegasus)],
        Payment::from_pool(),
        Some(0),
    ));
    let back = s.find_on_battlefield(P0, &PARK_HEIGHTS_PEGASUS).unwrap();
    assert!(s.object(back).unwrap().tapped);
}

/// `Some(mode)` of Obscura Charm cast with the three colours, for refusals.
fn try_cast_mode(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &OBSCURA_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Obscura Charm, second mode: counters an instant or sorcery spell, not a
/// creature spell.
#[test]
fn obscura_charm_counters_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[OBSCURA_CHARM, OPT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST; 2])
        .build();
    let with_opt = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt_spell = spell_at(&with_opt, 0);
    let s2 = resolve_top(&cast_mode(
        &with_opt,
        P0,
        &OBSCURA_CHARM,
        vec![Target::Object(opt_spell)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s2.stack.is_empty(), "Opt was countered: {:?}", s2.stack);
    assert!(s2.pending.is_none());

    let with_bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears_spell = spell_at(&with_bears, 0);
    let card = with_bears.find_in_hand(P0, &OBSCURA_CHARM).unwrap();
    assert!(
        apply(
            &with_bears,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bears_spell)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "a creature spell isn't an instant or sorcery"
    );
}

/// Obscura Charm, third mode: destroys a creature with mana value 3 or less,
/// not one with a greater mana value.
#[test]
fn obscura_charm_destroys_a_cheap_creature() {
    let s = Scenario::new()
        .hand(P0, &[OBSCURA_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast_mode(&s, vec![Target::Object(angel)], 2).is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OBSCURA_CHARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Obscura Interceptor: flash and lifelink; it connives when it enters and
/// then returns up to one target spell to its owner's hand.
#[test]
fn obscura_interceptor_connives_then_returns_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[OBSCURA_INTERCEPTOR, OPT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let with_opt = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt_spell = spell_at(&with_opt, 0);
    // Flash: cast with a spell on the stack.
    let s = cast(
        &with_opt,
        P0,
        &OBSCURA_INTERCEPTOR,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &OBSCURA_INTERCEPTOR).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert_eq!(s.stack.len(), 2, "Opt and the enters trigger");
    let s = resolve_top(&s);
    // Connived (drew, discarded the Forest), then the reflexive target.
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(opt_spell)]));
    assert!(s.find_in_hand(P0, &OPT).is_some(), "Opt is back in hand");
    assert!(s.stack.is_empty() || s.stack.len() == 1);
}

/// Ognis, the Dragon's Lash: a creature you control with haste attacking
/// creates a tapped Treasure; one without haste doesn't.
#[test]
fn ognis_makes_a_tapped_treasure_when_a_hasty_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OGNIS_THE_DRAGONS_LASH, BEAR_CUB])
        .build();
    let ognis = s.find_on_battlefield(P0, &OGNIS_THE_DRAGONS_LASH).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Without haste: nothing.
    let none = attack(&s, P0, &[cub], P1);
    assert!(none.stack.is_empty());
    // Ognis itself has haste.
    let s = resolve_top(&attack(&s, P0, &[ognis], P1));
    let treasure = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Treasure Token")
        .map(|o| o.id)
        .expect("a Treasure");
    assert!(s.object(treasure).unwrap().tapped);
}

/// Ognis: an opponent's hasty creature attacking doesn't trigger it.
#[test]
fn ognis_ignores_opposing_hasty_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OGNIS_THE_DRAGONS_LASH])
        .battlefield(P1, &[MAESTROS_DIABOLIST])
        .build();
    let theirs = s.find_on_battlefield(P1, &MAESTROS_DIABOLIST).unwrap();
    let s = attack(&s, P1, &[theirs], P0);
    assert!(
        s.permanents().all(|o| o.card.name != "Treasure Token"),
        "no Treasure"
    );
}

/// Park Heights Pegasus: combat damage to a player draws a card only if two
/// or more creatures entered under your control this turn.
#[test]
fn park_heights_pegasus_draws_after_two_creatures_entered() {
    // Two creatures entered this turn: cast two creatures first.
    let s = Scenario::new()
        .battlefield(P0, &[PARK_HEIGHTS_PEGASUS])
        .hand(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .library(P0, &[FOREST; 4])
        .unknown_library(P1, 5)
        .build();
    let pegasus = s.find_on_battlefield(P0, &PARK_HEIGHTS_PEGASUS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&hit_unblocked(&s, pegasus));
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // One creature only: no card.
    let s = Scenario::new()
        .battlefield(P0, &[PARK_HEIGHTS_PEGASUS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST; 4])
        .unknown_library(P1, 5)
        .build();
    let pegasus = s.find_on_battlefield(P0, &PARK_HEIGHTS_PEGASUS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&hit_unblocked(&s, pegasus));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand);
}

/// Queza, Augur of Agonies: each time you draw, target opponent loses 1
/// life and you gain 1 life; an opponent's draw doesn't trigger it.
#[test]
fn queza_drains_when_you_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEZA_AUGUR_OF_AGONIES])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Opt scries 1 first, then draws; the trigger targets the opponent.
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        keep_all(&s)
    } else {
        s
    };
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Raffine, Scheming Seer: whenever you attack, target attacking creature
/// connives X, X the number of attacking creatures.
#[test]
fn raffine_connives_x_for_the_number_of_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAFFINE_SCHEMING_SEER, BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, SERRA_ANGEL, FOREST, FOREST])
        .build();
    let raffine = s.find_on_battlefield(P0, &RAFFINE_SCHEMING_SEER).unwrap();
    assert!(s.has_keyword(raffine, Keyword::Flying));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[cub, bears], P1);
    // The target must be attacking: Raffine isn't.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(raffine)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    // Two attackers: draws two Angels, discards two cards (it had none
    // before): both drawn cards are the only candidates.
    assert_eq!(s.player(P0).hand.len(), 0, "{:?}", s.pending);
    // Two nonland cards discarded: two +1/+1 counters.
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Raffine: ward {1}.
#[test]
fn raffine_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[RAFFINE_SCHEMING_SEER])
        .build();
    let raffine = s.find_on_battlefield(P0, &RAFFINE_SCHEMING_SEER).unwrap();
    assert_eq!((s.power(raffine), s.toughness(raffine)), (Some(1), Some(4)));
    assert!(
        s.abilities_of(raffine)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {1}")))
    );
}

/// Rigo, Streetwise Mentor: enters with a shield counter.
#[test]
fn rigo_enters_with_a_shield_counter() {
    let s = Scenario::new()
        .hand(P0, &[RIGO_STREETWISE_MENTOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIGO_STREETWISE_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    let rigo = s.find_on_battlefield(P0, &RIGO_STREETWISE_MENTOR).unwrap();
    assert_eq!(s.object(rigo).unwrap().counter(&CounterKind::shield()), 1);
    assert!(s.characteristics(rigo).unwrap().is_legendary());
}

/// Rigo: attacking a player with creatures of power 1 or less draws a card
/// (once, however many attack); with only bigger creatures it doesn't.
#[test]
fn rigo_draws_when_a_small_creature_attacks() {
    let small = || {
        CardDefinition::creature(
            OracleId::new("test-small-cub"),
            "Small Cub",
            "{0}",
            &["Bear"],
            1,
            1,
        )
    };
    let position = |attackers: &[OracleId], with_small: usize| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RIGO_STREETWISE_MENTOR])
            .battlefield(P0, attackers)
            .library(P0, &[FOREST; 4]);
        for _ in 0..with_small {
            sc = sc.permanent(P0, small());
        }
        sc.build()
    };
    let attackers_of = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name != "Rigo, Streetwise Mentor")
            .map(|o| o.id)
            .collect()
    };
    // Two small creatures attack: one trigger, one card.
    let s = position(&[], 2);
    let hand = s.player(P0).hand.len();
    let ids = attackers_of(&s);
    let s = attack(&s, P0, &ids, P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // A small and a big creature: it triggers (one or more with power 1 or less).
    let s = position(&[GRIZZLY_BEARS], 1);
    let ids = attackers_of(&s);
    let s = attack(&s, P0, &ids, P1);
    assert_eq!(s.stack.len(), 1);

    // Only a power-2 creature: no trigger.
    let s = position(&[GRIZZLY_BEARS], 0);
    let ids = attackers_of(&s);
    let s = attack(&s, P0, &ids, P1);
    assert!(s.stack.is_empty());
}

/// Void Rend: destroys a nonland permanent, not a land.
#[test]
fn void_rend_destroys_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[VOID_REND])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VOID_REND,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOID_REND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Void Rend can't be countered: a Counterspell on it does nothing.
#[test]
fn void_rend_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[VOID_REND])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &VOID_REND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let mut theirs = s.clone();
    theirs.priority = Some(P1);
    let s = cast(
        &theirs,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    // Counterspell resolves first and counters nothing; then Void Rend.
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Snooping Newsie: mills two when it enters; with five or more mana values
/// among cards in your graveyard it's 3/3 with lifelink, not before.
#[test]
fn snooping_newsie_grows_with_five_mana_values() {
    let s = Scenario::new()
        .hand(P0, &[SNOOPING_NEWSIE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .library(P0, &[SWAMP, FOREST, OPT])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SNOOPING_NEWSIE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let id = s.find_on_battlefield(P0, &SNOOPING_NEWSIE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(!s.has_keyword(id, Keyword::Lifelink));

    // Four distinct mana values: still not enough.
    let four = Scenario::new()
        .battlefield(P0, &[SNOOPING_NEWSIE])
        .graveyard(P0, &[SWAMP, OPT, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let id = four.find_on_battlefield(P0, &SNOOPING_NEWSIE).unwrap();
    assert_eq!(four.power(id), Some(2));
    // Five distinct (0, 1, 2, 5, 6): +1/+1 and lifelink.
    let five = Scenario::new()
        .battlefield(P0, &[SNOOPING_NEWSIE])
        .graveyard(P0, &[SWAMP, OPT, GRIZZLY_BEARS, SERRA_ANGEL, SHIVAN_DRAGON])
        .build();
    let id = five.find_on_battlefield(P0, &SNOOPING_NEWSIE).unwrap();
    assert_eq!((five.power(id), five.toughness(id)), (Some(3), Some(3)));
    assert!(five.has_keyword(id, Keyword::Lifelink));
}

/// Syndicate Infiltrator: 3/3 flier, 5/5 with five or more mana values among
/// cards in your graveyard (only your own graveyard counts).
#[test]
fn syndicate_infiltrator_gets_bigger_with_five_mana_values() {
    let position = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SYNDICATE_INFILTRATOR])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .build()
    };
    let s = position(&[SWAMP, OPT, GRIZZLY_BEARS, SERRA_ANGEL], &[SHIVAN_DRAGON]);
    let id = s.find_on_battlefield(P0, &SYNDICATE_INFILTRATOR).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = position(
        &[SWAMP, OPT, GRIZZLY_BEARS, SERRA_ANGEL, SHIVAN_DRAGON],
        &[],
    );
    let id = s.find_on_battlefield(P0, &SYNDICATE_INFILTRATOR).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Tainted Indulgence: draw two, then discard a card unless there are five or
/// more mana values among cards in your graveyard.
#[test]
fn tainted_indulgence_discards_unless_five_mana_values() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[TAINTED_INDULGENCE])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .library(P0, &[SWAMP, FOREST, FOREST])
            .build()
    };
    let s = resolve_top(&cast(
        &position(&[OPT]),
        P0,
        &TAINTED_INDULGENCE,
        vec![],
        Payment::from_pool(),
    ));
    // Two drawn, then a discard: the choice is between the two cards.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Discard { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let first = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![first]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.pending.is_none());

    // Five mana values already among the graveyard cards: no discard.
    let s = resolve_top(&cast(
        &position(&[SWAMP, OPT, GRIZZLY_BEARS, SERRA_ANGEL, SHIVAN_DRAGON]),
        P0,
        &TAINTED_INDULGENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no discard");
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Stimulus Package: enters with two Treasures; sacrificing a Treasure
/// creates a 1/1 green and white Citizen.
#[test]
fn stimulus_package_makes_treasures_and_citizens() {
    let s = Scenario::new()
        .hand(P0, &[STIMULUS_PACKAGE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STIMULUS_PACKAGE,
        vec![],
        Payment::from_pool(),
    )));
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Treasure Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(treasures(&s).len(), 2);
    let package = s.find_on_battlefield(P0, &STIMULUS_PACKAGE).unwrap();
    let index = ability_index(&s, package, "Sacrifice a Treasure");
    let t = treasures(&s)[0];
    let s = activate(
        &s,
        P0,
        package,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(t)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(treasures(&s).len(), 1);
    assert!(
        s.permanents()
            .any(|o| o.card.is_token && o.card.name == "Citizen Token")
    );
    // Without a Treasure there's nothing to sacrifice.
    let none = Scenario::new().battlefield(P0, &[STIMULUS_PACKAGE]).build();
    let package = none.find_on_battlefield(P0, &STIMULUS_PACKAGE).unwrap();
    let index = ability_index(&none, package, "Sacrifice a Treasure");
    assert!(activate(&none, P0, package, index, vec![], Payment::default()).is_err());
}

/// Rocco, Cabaretti Caterer: if cast, you may search for a creature card with
/// mana value X or less and put it onto the battlefield; a bigger one can't
/// be found, and the search may be declined.
#[test]
fn rocco_searches_for_a_creature_with_mana_value_x_or_less() {
    let position = || {
        Scenario::new()
            .hand(P0, &[ROCCO_CABARETTI_CATERER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, SWAMP])
            .build()
    };
    let s = position();
    let s = cast_x(
        &s,
        P0,
        &ROCCO_CABARETTI_CATERER,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &ROCCO_CABARETTI_CATERER)
            .is_some()
    );
    let s = resolve_top(&s);
    // "You may": accept, then choose among creatures with mana value 3 or less.
    let s = option(&s, P0, 1);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(
        candidates.len(),
        1,
        "only Grizzly Bears: Serra Angel costs 5"
    );
    let s = choose(&s, P0, candidates);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());

    // Declined: nothing is searched for.
    let s = position();
    let s = cast_x(
        &s,
        P0,
        &ROCCO_CABARETTI_CATERER,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());

    // X = 0: a creature with mana value 0 only, none in the library.
    let s = position();
    let s = cast_x(
        &s,
        P0,
        &ROCCO_CABARETTI_CATERER,
        vec![],
        0,
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Toluz, Clever Conductor: connives on entering; whenever you discard, the
/// cards are exiled from your graveyard; when it dies, the cards exiled with
/// Toluz: "exile them from your graveyard" — a card discarded into exile
/// (madness, 702.35a) isn't in the graveyard, so Toluz leaves it alone: the
/// madness trigger still finds it, and declining puts it into the
/// graveyard, where it stays.
#[test]
fn toluz_leaves_a_madness_card_in_exile_alone() {
    let frenzy = CardDefinition::sorcery(OracleId::new("test-frenzy"), "Test Frenzy", "{4}{R}")
        .spell(vec![], Effect::draw(2))
        .with_ability(Ability::madness("{R}"));
    let s = Scenario::new()
        .battlefield(P0, &[TOLUZ_CLEVER_CONDUCTOR])
        .permanent(P0, discarder())
        .card_in_hand(P0, frenzy)
        .unknown_library(P0, 3)
        .build();
    let toluz = s.find_on_battlefield(P0, &TOLUZ_CLEVER_CONDUCTOR).unwrap();
    let card = s.find_in_hand_named(P0, "Test Frenzy").unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let mut s = activate(&s, P0, discarder, 0, vec![], discard).unwrap();
    // Toluz's trigger resolves first (while the card is in exile), then the
    // madness trigger (declined), then the discarder's ability.
    let mut toluz_resolved = false;
    while !s.stack.is_empty() || s.pending.is_some() {
        if s.pending.is_some() {
            assert!(
                toluz_resolved,
                "Toluz's trigger resolves first: {:?}",
                s.pending
            );
            s = option(&s, P0, 0);
            continue;
        }
        if s.stack.last().unwrap().source_object() == toluz {
            toluz_resolved = true;
        }
        s = resolve_top(&s);
    }
    let named = |ids: Vec<ObjectId>| {
        ids.into_iter()
            .any(|id| s.object(id).is_some_and(|o| o.card.name == "Test Frenzy"))
    };
    assert!(
        named(s.player(P0).graveyard.clone()),
        "declined: into the graveyard"
    );
    assert!(!named(s.exile.clone()));
}

/// it go to their owners' hands.
#[test]
fn toluz_exiles_your_discards_and_returns_them_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[TOLUZ_CLEVER_CONDUCTOR, OPT])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[SWAMP, FOREST, FOREST])
        .build();
    let s = cast(
        &s,
        P0,
        &TOLUZ_CLEVER_CONDUCTOR,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    // Connive: drew a Swamp; hand is Opt and Swamp, discard one.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Discard { .. },
                ..
            })
        ),
        "expected a discard, got {:?}",
        s.pending
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    let s = resolve_top(&s);
    let toluz = s.find_on_battlefield(P0, &TOLUZ_CLEVER_CONDUCTOR).unwrap();
    // Opt is nonland: a +1/+1 counter, and it was exiled, not left in the graveyard.
    assert_eq!(
        s.object(toluz)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(
        s.player(P0).graveyard.is_empty(),
        "exiled from the graveyard"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&OPT))
    );

    // Toluz dies: the exiled card goes to its owner's hand.
    let mut dying = s.clone();
    dying.object_mut(toluz).unwrap().damage = 10;
    let dead = act(&dying, GameAction::pass(dying.priority.unwrap()));
    let dead = if dead.stack.is_empty() {
        dead
    } else {
        resolve_top(&dead)
    };
    assert!(dead.find_in_hand(P0, &OPT).is_some(), "{:?}", dead.stack);
}

/// Ziatora's end-step trigger up to its first decision, with P0 controlling
/// Ziatora and `others`.
fn ziatora_end_step(others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[ZIATORA_THE_INCINERATOR])
        .battlefield(P0, others)
        .build();
    advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
}

/// Ziatora, the Incinerator: sacrificing another creature at your end step
/// deals damage equal to its power to any target and makes three Treasures.
#[test]
fn ziatora_sacrifices_a_creature_for_damage_and_treasures() {
    let s = ziatora_end_step(&[SERRA_ANGEL, GRIZZLY_BEARS]);
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    // "Another creature": Ziatora itself isn't offered.
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 2);
            let ziatora = s.find_on_battlefield(P0, &ZIATORA_THE_INCINERATOR).unwrap();
            assert!(!candidates.contains(&ziatora));
        }
        other => panic!("expected a sacrifice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    // The reflexive trigger asks for a target.
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "Serra Angel's power is 4");
    let treasures = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 3);
}

/// Ziatora: "that creature's power" is the sacrificed creature's as it last
/// existed on the battlefield (rule 608.2h; the reflexive trigger refers to
/// the sacrificed permanent, 603.12): its +1/+1 counters count.
#[test]
fn ziatora_uses_the_sacrificed_creatures_last_known_power() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[ZIATORA_THE_INCINERATOR, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "the Bears were 4/4");
}

/// Ziatora: declining the sacrifice does nothing.
#[test]
fn ziatora_may_decline_to_sacrifice() {
    let s = resolve_top(&ziatora_end_step(&[GRIZZLY_BEARS]));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.permanents().all(|o| o.card.name != "Treasure Token"));
}

/// Ziatora: with no other creature there's nothing to sacrifice.
#[test]
fn ziatora_needs_another_creature() {
    let s = resolve_top(&ziatora_end_step(&[]));
    assert!(s.pending.is_none());
    assert!(s.permanents().all(|o| o.card.name != "Treasure Token"));
    assert!(
        s.find_on_battlefield(P0, &ZIATORA_THE_INCINERATOR)
            .is_some()
    );
}

/// Unleash the Inferno: 7 damage to a creature or planeswalker; the excess
/// lets you destroy an opponent's artifact or enchantment with mana value no
/// greater than it.
#[test]
fn unleash_the_inferno_destroys_a_permanent_with_mana_value_up_to_the_excess() {
    let position = || {
        Scenario::new()
            .hand(P0, &[UNLEASH_THE_INFERNO])
            .battlefield(P1, &[GRIZZLY_BEARS, OBSCURA_ASCENDANCY, STIMULUS_PACKAGE])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    // Grizzly Bears has toughness 2: excess 5. Obscura Ascendancy (mana value
    // 3) is destroyable; Stimulus Package (4) too (5 >= 4).
    let s = position();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ascendancy = s.find_on_battlefield(P1, &OBSCURA_ASCENDANCY).unwrap();
    let s = cast(
        &s,
        P0,
        &UNLEASH_THE_INFERNO,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![Target::Object(ascendancy)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &OBSCURA_ASCENDANCY).is_none());
    assert!(s.find_on_battlefield(P1, &STIMULUS_PACKAGE).is_some());
}

/// Unleash the Inferno: a mana value greater than the excess isn't a legal
/// target (excess 1 on a 6-toughness creature: only mana value 1 or less),
/// and with no excess nothing is destroyed.
#[test]
fn unleash_the_inferno_limits_the_mana_value_to_the_excess() {
    // Serra Angel has toughness 4: excess 3; Stimulus Package costs 4.
    let s = Scenario::new()
        .hand(P0, &[UNLEASH_THE_INFERNO])
        .battlefield(P1, &[SERRA_ANGEL, STIMULUS_PACKAGE, OBSCURA_ASCENDANCY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let package = s.find_on_battlefield(P1, &STIMULUS_PACKAGE).unwrap();
    let ascendancy = s.find_on_battlefield(P1, &OBSCURA_ASCENDANCY).unwrap();
    let s = cast(
        &s,
        P0,
        &UNLEASH_THE_INFERNO,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(package)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4 exceeds the excess of 3"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(ascendancy)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &OBSCURA_ASCENDANCY).is_none());
}

/// Unleash the Inferno: no excess damage (a creature with toughness 7 or
/// more), no reflexive trigger.
#[test]
fn unleash_the_inferno_without_excess_does_nothing_more() {
    let s = Scenario::new()
        .hand(P0, &[UNLEASH_THE_INFERNO])
        .battlefield(P1, &[SOUL_OF_EMANCIPATION, OBSCURA_ASCENDANCY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let soul = s.find_on_battlefield(P1, &SOUL_OF_EMANCIPATION).unwrap();
    let s = cast(
        &s,
        P0,
        &UNLEASH_THE_INFERNO,
        vec![Target::Object(soul)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // 7 damage on a 5/7: lethal, exactly no excess.
    assert!(s.find_on_battlefield(P1, &SOUL_OF_EMANCIPATION).is_none());
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &OBSCURA_ASCENDANCY).is_some());
}

/// Soul of Emancipation: destroys up to three other target nonland
/// permanents and each one's controller creates a 3/3 flying Angel.
#[test]
fn soul_of_emancipation_gives_each_controller_an_angel() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_OF_EMANCIPATION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_OF_EMANCIPATION,
        vec![],
        Payment::from_pool(),
    ));
    let soul = s.find_on_battlefield(P0, &SOUL_OF_EMANCIPATION).unwrap();
    // A land isn't a legal target, nor is the Soul itself.
    for bad in [forest, soul] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(cub),
            Target::Object(bears),
            Target::Object(angel),
        ],
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let angels = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Angel Token" && o.controller == p)
            .count()
    };
    assert_eq!(angels(P0), 1);
    assert_eq!(angels(P1), 2);
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Angel Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
    assert!(s.has_keyword(token, Keyword::Flying));
}

/// Soul of Emancipation: destroy first, then the Angels (rule 608.2c: in
/// the order written). A destroyed Doubling Season among the targets no
/// longer doubles its controller's Angels, though that permanent still
/// gives them one (608.2h: judged as it last existed).
#[test]
fn soul_of_emancipation_destroys_before_creating_the_angels() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_OF_EMANCIPATION])
        .battlefield(P1, &[DOUBLING_SEASON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let season = s.find_on_battlefield(P1, &DOUBLING_SEASON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_OF_EMANCIPATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(season), Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &DOUBLING_SEASON).is_none());
    let angels = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Angel Token" && o.controller == P1)
        .count();
    assert_eq!(angels, 2, "one per destroyed permanent, not doubled");
}

/// Soul of Emancipation: a target that left the battlefield before the
/// ability resolved is illegal (608.2b) and gives no Angel.
#[test]
fn soul_of_emancipation_gives_no_angel_for_an_illegal_target() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_OF_EMANCIPATION, UNSUMMON])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_OF_EMANCIPATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(angel)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Angel Token" && o.controller == P1)
            .count(),
        1,
        "only the destroyed Serra Angel gives an Angel"
    );
}

/// Soul of Emancipation: a target that isn't destroyed (indestructible) still
/// gives its controller an Angel; fewer targets are fine ("up to three").
#[test]
fn soul_of_emancipation_counts_an_indestructible_target() {
    let tough = CardDefinition::creature(
        OracleId::new("test-indestructible-golem"),
        "Test Golem",
        "{0}",
        &["Golem"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .hand(P0, &[SOUL_OF_EMANCIPATION])
        .permanent(P1, tough)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let golem = s
        .permanents()
        .find(|o| o.card.name == "Test Golem")
        .map(|o| o.id)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_OF_EMANCIPATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(golem)]);
    let s = resolve_top(&s);
    assert!(s.object(golem).is_some(), "indestructible survives");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Angel Token" && o.controller == P1)
            .count(),
        1
    );
}

/// A sacrifice outlet for tests: "Sacrifice a creature: You gain 1 life."
fn test_altar() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Sacrifice a creature: You gain 1 life."),
    )
}

/// Sacrifices `victim` to the Test Altar and returns the state with the
/// Ascendancy's trigger waiting on the stack (above the altar's ability).
fn sacrifice_to_altar(s: &GameState, victim: ObjectId) -> GameState {
    let altar = s
        .permanents()
        .find(|o| o.card.name == "Test Altar")
        .map(|o| o.id)
        .unwrap();
    let index = ability_index(s, altar, "Sacrifice a creature");
    activate(
        s,
        P0,
        altar,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::default()
        },
    )
    .unwrap()
}

/// Riveteers Ascendancy: sacrificing a creature lets you return a creature
/// card with lesser mana value tapped; only the first time each turn, and a
/// greater or equal mana value isn't a legal target.
#[test]
fn riveteers_ascendancy_returns_a_lesser_creature_once_each_turn() {
    let cheap =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{G}", &["Elf"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[RIVETEERS_ASCENDANCY, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .permanent(P0, test_altar())
        .card_in_graveyard(P0, cheap("Cheap Elf One"))
        .card_in_graveyard(P0, cheap("Cheap Elf Two"))
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let in_gy = |s: &GameState, name: &str| {
        s.player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|c| s.object(*c).unwrap().card.name == name)
            .unwrap()
    };
    let s = sacrifice_to_altar(&s, bears[0]);
    // The trigger is on top of the altar's ability: choose its target. Mana
    // value 2 (Bears, Angel in the graveyard is 5) isn't lesser than 2.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s
    } else {
        panic!("expected the trigger's target, got {:?}", s.pending)
    };
    for bad in [in_gy(&s, "Serra Angel"), in_gy(&s, "Grizzly Bears")] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value 2 or more isn't lesser than 2"
        );
    }
    let one = in_gy(&s, "Cheap Elf One");
    let s = choose_targets(&s, P0, vec![Target::Object(one)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let elf = s
        .permanents()
        .find(|o| o.card.name == "Cheap Elf One")
        .map(|o| o.id)
        .expect("returned");
    assert!(s.object(elf).unwrap().tapped);

    // A second sacrifice this turn: the trigger resolves but does nothing.
    let s = resolve_top(&s);
    let bears2 = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = sacrifice_to_altar(&s, bears2);
    let two = in_gy(&s, "Cheap Elf Two");
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(two)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(
        s.permanents().all(|o| o.card.name != "Cheap Elf Two"),
        "only once each turn"
    );
}

/// Riveteers Ascendancy: declining the return doesn't use up the turn's
/// chance.
#[test]
fn riveteers_ascendancy_declined_return_isnt_used_up() {
    let cheap = CardDefinition::creature(
        OracleId::new("cheap-elf"),
        "Cheap Elf",
        "{G}",
        &["Elf"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[RIVETEERS_ASCENDANCY, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .permanent(P0, test_altar())
        .card_in_graveyard(P0, cheap)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let elf = s.player(P0).graveyard[0];
    let s = sacrifice_to_altar(&s, bears[0]);
    let s = choose_targets(&s, P0, vec![Target::Object(elf)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.permanents().all(|o| o.card.name != "Cheap Elf"));
    let s = resolve_top(&s);
    let s = sacrifice_to_altar(&s, bears[1]);
    let elf = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Cheap Elf")
        .unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(elf)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.permanents().any(|o| o.card.name == "Cheap Elf"));
}

/// Riveteers Charm, first mode: the opponent sacrifices a creature or
/// planeswalker with the greatest mana value among those they control.
#[test]
fn riveteers_charm_makes_the_opponent_sacrifice_their_priciest() {
    let s = Scenario::new()
        .hand(P0, &[RIVETEERS_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RIVETEERS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "only theirs"
    );
}

/// Riveteers Charm, first mode with a tie: they choose which of the equal
/// ones.
#[test]
fn riveteers_charm_lets_them_choose_between_equal_mana_values() {
    let s = Scenario::new()
        .hand(P0, &[RIVETEERS_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let ids = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RIVETEERS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let s = choose(&s, P1, vec![ids[1]]);
    assert!(s.object(ids[0]).is_some());
    assert!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len() == 1);
}

/// Riveteers Charm, second mode: exile the top three cards and play them
/// until your next end step.
#[test]
fn riveteers_charm_lets_you_play_the_top_three_until_your_end_step() {
    let s = Scenario::new()
        .hand(P0, &[RIVETEERS_CHARM])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[FOREST, GRIZZLY_BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
        .library(P1, &[SWAMP; 5])
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RIVETEERS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
    let forest = exiled(&s, &FOREST);
    // Playable now...
    let now = act(&s, GameAction::play_land(P0, forest).build());
    assert!(now.find_on_battlefield(P0, &FOREST).is_some());
    // ...but not after the end step.
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(
        apply(
            &later,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Riveteers Charm, third mode: exile target player's graveyard (only that
/// player's).
#[test]
fn riveteers_charm_exiles_a_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RIVETEERS_CHARM])
        .graveyard(P0, &[OPT])
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RIVETEERS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2, "Opt and the Charm");
}

/// Meeting of the Five: exiles the top ten; spells with exactly three colors
/// from among them may be cast this turn (not two-coloured or mono-coloured
/// ones, nor lands), and the mana only pays for exactly-three-colour spells.
#[test]
fn meeting_of_the_five_casts_three_color_spells_with_restricted_mana() {
    let s = Scenario::new()
        .hand(P0, &[MEETING_OF_THE_FIVE, GRIZZLY_BEARS, OBSCURA_CHARM])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(
            P0,
            &[
                VOID_REND,
                PARK_HEIGHTS_PEGASUS,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                SWAMP,
            ],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEETING_OF_THE_FIVE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 10);
    assert_eq!(s.player(P0).library.len(), 1);
    let pool = &s.player(P0).mana_pool;
    for c in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(pool.get(c), 2, "{c:?}");
    }
    // Not a two-coloured spell, a mono-coloured one or a land from exile.
    let pegasus = exiled(&s, &PARK_HEIGHTS_PEGASUS);
    assert!(cast_from(&s, P0, pegasus, vec![], Payment::from_pool()).is_err());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    let forest = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The mana doesn't pay for a mono-coloured spell from hand.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // A three-coloured spell from exile is cast with it.
    let rend = exiled(&s, &VOID_REND);
    let bears_hand = s.find_on_battlefield(P1, &GRIZZLY_BEARS);
    assert!(bears_hand.is_none());
    let target = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .add_to(&s);
    let angel = target.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cheap = target.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast_state = cast_from(
        &target,
        P0,
        rend,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    let resolved = resolve_top(&cast_state);
    assert!(resolved.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // And so is the Charm from hand, with the same mana.
    let charm = try_cast_mode_from(&target, 2, vec![Target::Object(cheap)]);
    assert!(charm.is_ok(), "{:?}", charm.err());
}

/// Obscura Charm cast from P0's hand in mode `mode` with `targets`, paying from
/// the pool.
fn try_cast_mode_from(
    s: &GameState,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &OBSCURA_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Obscura Interceptor: the spell target is optional ("up to one"); a nonland
/// card discarded to connive puts a +1/+1 counter on it.
#[test]
fn obscura_interceptor_may_return_no_spell() {
    let s = Scenario::new()
        .hand(P0, &[OBSCURA_INTERCEPTOR, OPT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST, FOREST])
        .build();
    let with_opt = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = cast(
        &with_opt,
        P0,
        &OBSCURA_INTERCEPTOR,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &OPT).is_none(),
        "Opt stayed on the stack or resolved"
    );
    let id = s.find_on_battlefield(P0, &OBSCURA_INTERCEPTOR).unwrap();
    // It drew a Forest and discarded it (the only card): no counter.
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Corpse Explosion, cast exiling P0's `exiled` creature card from the
/// graveyard; P1 has a Hill Giant (3/3) and P0 Reverberate in hand.
fn corpse_explosion_cast(exiled: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[CORPSE_EXPLOSION, REVERBERATE])
        .graveyard(P0, std::slice::from_ref(exiled))
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, exiled).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let explosion = s.find_in_hand(P0, &CORPSE_EXPLOSION).unwrap();
    let s = cast_from(
        &s,
        P0,
        explosion,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Exile(card)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, exiled).is_none(),
        "exiled as the cost"
    );
    (s, giant)
}

/// Corpse Explosion deals damage equal to the exiled card's power to each
/// creature (Grizzly Bears exiled: 2 to the Hill Giant).
#[test]
fn corpse_explosion_deals_the_exiled_cards_power_to_each_creature() {
    let (s, giant) = corpse_explosion_cast(&GRIZZLY_BEARS);
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Rules 707.10 / 118.8 / 608.2h: a copy of Corpse Explosion (Reverberate)
/// knows the card exiled to pay the original's cost: 2 + 2 kills the Hill
/// Giant.
#[test]
fn corpse_explosion_copy_reads_the_exiled_card() {
    let (s, giant) = corpse_explosion_cast(&GRIZZLY_BEARS);
    let spell = spell_at(&s, 0);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &REVERBERATE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let mut guard = 0;
    while !s.stack.is_empty() && guard < 10 {
        if s.pending.is_some() {
            s = option(&s, P0, 0);
        }
        s = resolve_top(&s);
        guard += 1;
    }
    assert!(s.object(giant).is_none(), "4 damage kills the Hill Giant");
}

/// Civil Servant: "another untapped Citizen you control" can be a
/// noncreature Citizen permanent (a changeling artifact).
#[test]
fn civil_servant_taps_a_noncreature_citizen() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CIVIL_SERVANT, FIRDOCH_CORE])
        .build();
    let servant = s.find_on_battlefield(P0, &CIVIL_SERVANT).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[servant], P1));
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![core])
    } else {
        s
    };
    assert!(s.object(core).unwrap().tapped);
    assert_eq!(s.power(servant), Some(3));
}

/// The creature that comes back under your control as Lagrella leaves gets
/// the counters; the opponent's doesn't.
#[test]
fn lagrella_gives_counters_to_your_returned_creature() {
    let s = Scenario::new()
        .hand(P0, &[LAGRELLA_THE_MAGPIE, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &LAGRELLA_THE_MAGPIE, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = resolve_top(&s);
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &HILL_GIANT);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let lagrella = bf(&s, P0, &LAGRELLA_THE_MAGPIE);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(lagrella)]));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// A creature you control but don't own returns to its owner, without
/// counters; "any number" may be none.
#[test]
fn lagrella_can_exile_nothing() {
    let s = Scenario::new()
        .hand(P0, &[LAGRELLA_THE_MAGPIE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = play(&s, P0, &LAGRELLA_THE_MAGPIE, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Unchosen, Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// One collected card each turn, paid with any color; Evelyn's successor
/// may play what an earlier one exiled.
#[test]
fn evelyn_plays_one_collected_card_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[EVELYN_THE_COVETOUS])
        .library(P0, &[SHOCK, FOREST])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &EVELYN_THE_COVETOUS, vec![]));
    let (shock, bolt) = (exiled(&s, &SHOCK), exiled(&s, &LIGHTNING_BOLT));
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let target = vec![Target::Player(P1)];
    let first = cast_from(&s, P0, bolt, target.clone(), Payment::from_pool()).unwrap();
    let after = resolve_top(&first);
    assert_eq!(after.player(P1).life, 17);
    assert!(cast_from(&after, P0, shock, target, Payment::from_pool()).is_err());
}

#[test]
fn evelyn_ignores_cards_exiled_by_others() {
    let s = Scenario::new()
        .battlefield(P0, &[EVELYN_THE_COVETOUS])
        .exile(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = s;
    let shock = exiled(&s, &SHOCK);
    let counter = CounterKind::Named("collection".to_string());
    s.object_mut(shock).unwrap().counters.insert(counter, 1);
    let target = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, target, Payment::from_pool()).is_err());
}

/// The Fence uses the chosen permanent's ability with any mana, and the
/// permanent can't.
#[test]
fn scheming_fence_takes_the_chosen_permanents_abilities() {
    let s = Scenario::new()
        .hand(P0, &[SCHEMING_FENCE])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = play(&s, P0, &SCHEMING_FENCE, vec![]);
    let s = choose(&s, P0, vec![dragon]);
    let fence = bf(&s, P0, &SCHEMING_FENCE);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let s = resolve_top(&use_ability(&s, P0, &SCHEMING_FENCE, "{R}", vec![]).unwrap());
    assert_eq!(pt(&s, fence), (3, 3));
    let s = act(&s, GameAction::pass(P0));
    assert!(use_ability(&s, P1, &SHIVAN_DRAGON, "{R}", vec![]).is_err());
}

#[test]
fn scheming_fence_doesnt_take_loyalty_abilities() {
    let s = Scenario::new()
        .hand(P0, &[SCHEMING_FENCE])
        .battlefield(P1, &[JACE_BELEREN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = choose(&play(&s, P0, &SCHEMING_FENCE, vec![]), P0, vec![jace]);
    let fence = bf(&s, P0, &SCHEMING_FENCE);
    assert!(
        !s.abilities_of(fence)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}
