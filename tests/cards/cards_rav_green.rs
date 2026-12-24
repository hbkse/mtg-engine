//! Behaviour tests for the green Ravnica: City of Guilds (RAV) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Golgari Brownscale: "When this card is put into your hand from your
/// graveyard, you gain 2 life. Dredge 2". Dredging it returns it, so it
/// triggers (rule 603.10a).
#[test]
fn golgari_brownscale_dredged_gains_life() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[GOLGARI_BROWNSCALE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GOLGARI_BROWNSCALE).is_some());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Golgari Brownscale ruling: "The first ability triggers when Golgari
/// Brownscale returns to your hand from your graveyard for any reason, not
/// just when you use its dredge ability."
#[test]
fn golgari_brownscale_returned_by_an_effect_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_DEAD])
        .graveyard(P0, &[GOLGARI_BROWNSCALE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_DEAD,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GOLGARI_BROWNSCALE).is_some());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn tokens_of(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && o.card.is_token
        })
        .collect()
}

/// Bramble Elemental: "Whenever an Aura becomes attached to this creature, create
/// two 1/1 green Saproling creature tokens."
#[test]
fn bramble_elemental_makes_saprolings_for_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLE_ELEMENTAL])
        .hand(P0, &[MOLDERVINE_CLOAK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let elem = s.find_on_battlefield(P0, &BRAMBLE_ELEMENTAL).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &MOLDERVINE_CLOAK,
        vec![Target::Object(elem)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens_of(&c, P0).len(), 2);
    assert_eq!(c.power(elem), Some(7));
}

/// Carven Caryatid: "Defender. When this creature enters, draw a card."
#[test]
fn carven_caryatid_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[CARVEN_CARYATID])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &CARVEN_CARYATID,
        vec![],
        Payment::from_pool(),
    )));
    let id = c.find_on_battlefield(P0, &CARVEN_CARYATID).unwrap();
    assert!(c.has_keyword(id, Keyword::Defender));
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!((c.power(id), c.toughness(id)), (Some(2), Some(5)));
}

/// Dowsing Shaman: "{2}{G}, {T}: Return target enchantment card from your
/// graveyard to your hand."
#[test]
fn dowsing_shaman_recurs_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[DOWSING_SHAMAN])
        .graveyard(P0, &[MOLDERVINE_CLOAK, GRIZZLY_BEARS])
        .graveyard(P1, &[PERILOUS_FORAYS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shaman = s.find_on_battlefield(P0, &DOWSING_SHAMAN).unwrap();
    let cloak = s.find_in_graveyard(P0, &MOLDERVINE_CLOAK).unwrap();
    let theirs = s.find_in_graveyard(P1, &PERILOUS_FORAYS).unwrap();
    let i = ability_index(&s, shaman, "Return target enchantment");
    assert!(
        activate(
            &s,
            P0,
            shaman,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "your graveyard only"
    );
    let c = settle(
        &activate(
            &s,
            P0,
            shaman,
            i,
            vec![Target::Object(cloak)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_hand(P0, &MOLDERVINE_CLOAK).is_some());
}

/// Dryad's Caress: "You gain 1 life for each creature on the battlefield. If {W}
/// was spent to cast this spell, untap all creatures you control."
#[test]
fn dryads_caress_gains_life_and_untaps_with_white() {
    let build = |white: bool| {
        let mut sc = Scenario::new()
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DRYADS_CARESS])
            .mana(P0, ManaType::Green, 2);
        sc = if white {
            sc.mana(P0, ManaType::White, 1)
                .mana(P0, ManaType::Colorless, 3)
        } else {
            sc.mana(P0, ManaType::Colorless, 4)
        };
        sc.build()
    };
    for white in [true, false] {
        let s = build(white);
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let c = resolve_top(&cast(&s, P0, &DRYADS_CARESS, vec![], Payment::from_pool()));
        assert_eq!(c.player(P0).life, 22, "two creatures");
        assert_eq!(c.object(bears).unwrap().tapped, !white, "white: {white}");
    }
}

/// Elves of Deep Shadow: "{T}: Add {B}. This creature deals 1 damage to you." A
/// mana ability.
#[test]
fn elves_of_deep_shadow_adds_black_and_hurts() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVES_OF_DEEP_SHADOW])
        .build();
    let elf = s.find_on_battlefield(P0, &ELVES_OF_DEEP_SHADOW).unwrap();
    let c = activate(&s, P0, elf, 0, vec![], Payment::from_pool()).unwrap();
    assert!(c.stack.is_empty());
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(c.player(P0).life, 19);
}

/// Elvish Skysweeper: "{4}{G}, Sacrifice a creature: Destroy target creature with
/// flying."
#[test]
fn elvish_skysweeper_shoots_down_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_SKYSWEEPER, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sweeper = s.find_on_battlefield(P0, &ELVISH_SKYSWEEPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, sweeper, "Destroy target creature with flying");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, sweeper, i, vec![Target::Object(giant)], pay.clone()).is_err(),
        "no flying"
    );
    let c = settle(&activate(&s, P0, sweeper, i, vec![Target::Object(angel)], pay).unwrap());
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Fists of Ironwood: "Enchant creature. When this Aura enters, create two 1/1
/// green Saproling creature tokens. Enchanted creature has trample." Ruling: you
/// create the tokens even on another player's creature.
#[test]
fn fists_of_ironwood_makes_saprolings_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FISTS_OF_IRONWOOD])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &FISTS_OF_IRONWOOD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens_of(&c, P0).len(), 2);
    assert!(c.has_keyword(bears, Keyword::Trample));
}

/// Golgari Grave-Troll: "enters with a +1/+1 counter on it for each creature card
/// in your graveyard. {1}, Remove a +1/+1 counter: Regenerate. Dredge 6."
#[test]
fn golgari_grave_troll_counts_creature_cards_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_GRAVE_TROLL, LIGHTNING_BOLT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &GOLGARI_GRAVE_TROLL,
        vec![],
        Payment::from_pool(),
    )));
    let troll = c.find_on_battlefield(P0, &GOLGARI_GRAVE_TROLL).unwrap();
    assert_eq!(
        c.object(troll)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!((c.power(troll), c.toughness(troll)), (Some(2), Some(2)));
    // Regenerate against a Bolt (removing a counter makes it 1/1, then the shield
    // saves it from the damage).
    let bolt = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    );
    let i = ability_index(&bolt, troll, "Regenerate");
    let d = resolve_top(&activate(&bolt, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    let d = settle(&resolve_top(&d));
    assert!(d.find_on_battlefield(P0, &GOLGARI_GRAVE_TROLL).is_some());
}

/// Golgari Grave-Troll: "Dredge 6."
#[test]
fn golgari_grave_troll_dredges() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[GOLGARI_GRAVE_TROLL])
        .library(P0, &[FOREST; 8])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GOLGARI_GRAVE_TROLL).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Goliath Spider is a 7/6 with reach.
#[test]
fn goliath_spider_has_reach() {
    let s = Scenario::new().battlefield(P0, &[GOLIATH_SPIDER]).build();
    let id = s.find_on_battlefield(P0, &GOLIATH_SPIDER).unwrap();
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!((s.power(id), s.toughness(id)), (Some(7), Some(6)));
}

/// Greater Mossdog: a 3/3 with dredge 3.
#[test]
fn greater_mossdog_dredges() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[GREATER_MOSSDOG])
        .library(P0, &[FOREST; 5])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GREATER_MOSSDOG).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Hunted Troll: "When this creature enters, target opponent creates four 1/1 blue
/// Faerie creature tokens with flying. {G}: Regenerate this creature."
#[test]
fn hunted_troll_gives_the_opponent_four_faeries() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_TROLL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &HUNTED_TROLL, vec![], Payment::from_pool()));
    let troll = c.find_on_battlefield(P0, &HUNTED_TROLL).unwrap();
    assert_eq!((c.power(troll), c.toughness(troll)), (Some(8), Some(4)));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    let faeries = tokens_of(&c, P1);
    assert_eq!(faeries.len(), 4);
    for f in faeries {
        assert!(c.has_keyword(f, Keyword::Flying));
        assert!(c.characteristics(f).unwrap().has_subtype("Faerie"));
    }
}

/// Hunted Troll regenerates for {G}.
#[test]
fn hunted_troll_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNTED_TROLL])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let troll = s.find_on_battlefield(P0, &HUNTED_TROLL).unwrap();
    let c = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    );
    let c = cast(
        &c,
        P1,
        &SHOCK,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    );
    let c = act(&c, GameAction::pass(P1));
    let i = ability_index(&c, troll, "Regenerate");
    let c = resolve_top(&activate(&c, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    let c = settle(&resolve_top(&resolve_top(&c)));
    assert!(c.find_on_battlefield(P0, &HUNTED_TROLL).is_some());
}

/// Ivy Dancer: "{T}: Target creature gains forestwalk until end of turn."
#[test]
fn ivy_dancer_gives_forestwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[IVY_DANCER, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, SAVANNAH_LIONS])
        .build();
    let dancer = s.find_on_battlefield(P0, &IVY_DANCER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, dancer, "forestwalk");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            dancer,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(c.has_keyword(bears, Keyword::Forestwalk));
    let a = attack(&to_declare_attackers(&c), P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(lions, bears)]).is_err());
}

/// Life from the Loam: "Return up to three target land cards from your graveyard
/// to your hand. Dredge 3."
#[test]
fn life_from_the_loam_returns_up_to_three_lands() {
    let s = Scenario::new()
        .hand(P0, &[LIFE_FROM_THE_LOAM])
        .graveyard(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP, GRIZZLY_BEARS])
        .graveyard(P1, &[PLAINS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let targets: Vec<Target> = [FOREST, ISLAND, MOUNTAIN]
        .iter()
        .map(|l| Target::Object(s.find_in_graveyard(P0, l).unwrap()))
        .collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIFE_FROM_THE_LOAM,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 3);
    assert!(c.find_in_graveyard(P0, &SWAMP).is_some());
    // Not four, not a nonland card, not the opponent's graveyard.
    let four: Vec<Target> = [FOREST, ISLAND, MOUNTAIN, SWAMP]
        .iter()
        .map(|l| Target::Object(s.find_in_graveyard(P0, l).unwrap()))
        .collect();
    assert!(try_cast(&s, P0, &LIFE_FROM_THE_LOAM, four, Payment::from_pool()).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIFE_FROM_THE_LOAM,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Moldervine Cloak: "Enchant creature. Enchanted creature gets +3/+3. Dredge 2."
#[test]
fn moldervine_cloak_pumps_and_dredges() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MOLDERVINE_CLOAK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[MOLDERVINE_CLOAK])
        .library(P0, &[FOREST; 4])
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &MOLDERVINE_CLOAK).is_some());
}

/// Nullmage Shepherd: "Tap four untapped creatures you control: Destroy target
/// artifact or enchantment."
#[test]
fn nullmage_shepherd_taps_four_creatures_to_destroy() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NULLMAGE_SHEPHERD, GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let shep = s.find_on_battlefield(P0, &NULLMAGE_SHEPHERD).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine: Vec<ObjectId> = [NULLMAGE_SHEPHERD, GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let i = ability_index(&s, shep, "Destroy target artifact or enchantment");
    let pay = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, shep, i, vec![Target::Object(theirs)], pay(&mine)).is_err(),
        "a creature isn't an artifact or enchantment"
    );
    assert!(
        activate(&s, P0, shep, i, vec![Target::Object(ring)], pay(&mine[..3])).is_err(),
        "three isn't enough"
    );
    let c = settle(&activate(&s, P0, shep, i, vec![Target::Object(ring)], pay(&mine)).unwrap());
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    for id in mine {
        assert!(c.object(id).unwrap().tapped);
    }
}

/// Perilous Forays: "{1}, Sacrifice a creature: Search your library for a land card
/// with a basic land type, put it onto the battlefield tapped, then shuffle."
/// Ruling: a nonbasic land with a basic land type qualifies.
#[test]
fn perilous_forays_fetches_a_land_with_a_basic_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PERILOUS_FORAYS, GRIZZLY_BEARS])
        .library(P0, &[SOL_RING, OVERGROWN_TOMB, GOLGARI_GUILDGATE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let forays = s.find_on_battlefield(P0, &PERILOUS_FORAYS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, forays, "Search your library");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            forays,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    // The Guildgate has no basic land type: only the Tomb is offered.
    let gate = find_in_library(&c, P0, &GOLGARI_GUILDGATE).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![gate]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let tomb = find_in_library(&c, P0, &OVERGROWN_TOMB).unwrap();
    // The shock land asks about its life payment; declining it enters tapped anyway.
    let c = choose(&c, P0, vec![tomb]);
    let c = settle(&option(&c, P0, 0));
    let land = c.find_on_battlefield(P0, &OVERGROWN_TOMB).unwrap();
    assert!(c.object(land).unwrap().tapped);
}

/// Primordial Sage: "Whenever you cast a creature spell, you may draw a card."
#[test]
fn primordial_sage_draws_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMORDIAL_SAGE])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 2, "Shock and a card");
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 1);
    // A noncreature spell doesn't trigger it.
    let d = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(d.stack.len(), 1);
}

/// Rolling Spoil: "Destroy target land. If {B} was spent to cast this spell, all
/// creatures get -1/-1 until end of turn."
#[test]
fn rolling_spoil_shrinks_creatures_only_with_black() {
    let build = |black: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[FOREST, HILL_GIANT])
            .hand(P0, &[ROLLING_SPOIL])
            .mana(P0, ManaType::Green, 2);
        sc = if black {
            sc.mana(P0, ManaType::Black, 1)
                .mana(P0, ManaType::Colorless, 1)
        } else {
            sc.mana(P0, ManaType::Colorless, 2)
        };
        sc.build()
    };
    for black in [true, false] {
        let s = build(black);
        let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
        let c = settle(&resolve_top(&cast(
            &s,
            P0,
            &ROLLING_SPOIL,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )));
        assert!(c.find_on_battlefield(P1, &FOREST).is_none());
        assert_eq!(
            c.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none(),
            black,
            "2/1 Lions die only with black: {black}"
        );
        let giant = c.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        assert_eq!(c.power(giant), Some(if black { 2 } else { 3 }));
    }
}

/// Root-Kin Ally: "Convoke. Tap two untapped creatures you control: This creature
/// gets +2/+2 until end of turn."
#[test]
fn root_kin_ally_convokes_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[ROOT_KIN_ALLY])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![bears, giant, lions])],
        ..Payment::from_pool()
    };
    let c = settle(&resolve_top(&cast(&s, P0, &ROOT_KIN_ALLY, vec![], convoke)));
    let ally = c.find_on_battlefield(P0, &ROOT_KIN_ALLY).unwrap();
    assert!(c.has_keyword(ally, Keyword::Convoke));
    // Pump: tap two untapped creatures (the Ally and another).
    let s2 = Scenario::new()
        .battlefield(P0, &[ROOT_KIN_ALLY, GRIZZLY_BEARS])
        .build();
    let ally = s2.find_on_battlefield(P0, &ROOT_KIN_ALLY).unwrap();
    let bears = s2.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s2, ally, "+2/+2");
    let d = resolve_top(
        &activate(
            &s2,
            P0,
            ally,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![ally, bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((d.power(ally), d.toughness(ally)), (Some(5), Some(5)));
}

/// Scatter the Seeds: "Convoke. Create three 1/1 green Saproling creature tokens."
#[test]
fn scatter_the_seeds_makes_three_saprolings() {
    let s = Scenario::new()
        .hand(P0, &[SCATTER_THE_SEEDS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SCATTER_THE_SEEDS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears, giant])],
            ..Payment::from_pool()
        },
    )));
    assert_eq!(tokens_of(&c, P0).len(), 3);
    assert!(c.object(bears).unwrap().tapped && c.object(giant).unwrap().tapped);
}

/// Stone-Seeder Hierophant: "Landfall — Whenever a land you control enters, untap
/// this creature. {T}: Untap target land."
#[test]
fn stone_seeder_hierophant_untaps_lands_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_SEEDER_HIEROPHANT])
        .battlefield_tapped(P0, &[FOREST])
        .hand(P0, &[MOUNTAIN])
        .build();
    let hiero = s.find_on_battlefield(P0, &STONE_SEEDER_HIEROPHANT).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, hiero, "Untap target land");
    let c = settle(
        &activate(
            &s,
            P0,
            hiero,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!c.object(forest).unwrap().tapped);
    assert!(c.object(hiero).unwrap().tapped);
    let d = settle(&play_land(&c, P0, &MOUNTAIN));
    assert!(!d.object(hiero).unwrap().tapped, "landfall untaps it");
}

/// Sundering Vitae: "Convoke. Destroy target artifact or enchantment."
#[test]
fn sundering_vitae_convokes_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SOL_RING, SAVANNAH_LIONS])
        .hand(P0, &[SUNDERING_VITAE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![bears, giant])],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &SUNDERING_VITAE,
            vec![Target::Object(lions)],
            convoke.clone()
        )
        .is_err(),
        "a creature is neither an artifact nor an enchantment"
    );
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SUNDERING_VITAE,
        vec![Target::Object(ring)],
        convoke,
    )));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(c.object(bears).unwrap().tapped && c.object(giant).unwrap().tapped);
}

/// Transluminant: "{W}, Sacrifice this creature: Create a 1/1 white Spirit creature
/// token with flying at the beginning of the next end step."
#[test]
fn transluminant_makes_a_spirit_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSLUMINANT])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let tl = s.find_on_battlefield(P0, &TRANSLUMINANT).unwrap();
    let i = ability_index(&s, tl, "Sacrifice this creature");
    let c = resolve_top(&activate(&s, P0, tl, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.find_on_battlefield(P0, &TRANSLUMINANT).is_none());
    assert!(tokens_of(&c, P0).is_empty(), "not until the end step");
    let c = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    let spirits = tokens_of(&c, P0);
    assert_eq!(spirits.len(), 1);
    assert!(c.has_keyword(spirits[0], Keyword::Flying));
    assert_eq!(
        (c.power(spirits[0]), c.toughness(spirits[0])),
        (Some(1), Some(1))
    );
}

/// Transluminant ruling: used during the end step, the token waits for the next
/// turn's end step.
#[test]
fn transluminant_used_in_the_end_step_waits_a_turn() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .active_player(P0)
        .battlefield(P0, &[TRANSLUMINANT])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let tl = s.find_on_battlefield(P0, &TRANSLUMINANT).unwrap();
    let e = s.clone();
    let i = ability_index(&e, tl, "Sacrifice this creature");
    let turn = e.turn.number;
    let c = resolve_top(&activate(&e, P0, tl, i, vec![], Payment::from_pool()).unwrap());
    let c = advance_until(&c, |s| s.turn.number > turn);
    assert!(tokens_of(&c, P0).is_empty());
    let c = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = settle(&c);
    assert_eq!(tokens_of(&c, P0).len(), 1);
}

/// Trophy Hunter: "{1}{G}: 1 damage to target creature with flying. Whenever a
/// creature with flying dealt damage by this creature this turn dies, put a +1/+1
/// counter on this creature."
#[test]
fn trophy_hunter_grows_when_a_damaged_flier_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TROPHY_HUNTER])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let hunter = s.find_on_battlefield(P0, &TROPHY_HUNTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, hunter, "1 damage to target creature with flying");
    assert!(
        activate(
            &s,
            P0,
            hunter,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "no flying"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            hunter,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.object(angel).unwrap().damage, 1);
    // Three more damage from a Bolt kills the Angel; the damage by Hunter
    // earlier this turn is what counts.
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        c.object(hunter)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Trophy Hunter: a flier that died without being dealt damage by it gives no counter.
#[test]
fn trophy_hunter_ignores_fliers_it_didnt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TROPHY_HUNTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hunter = s.find_on_battlefield(P0, &TROPHY_HUNTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let c = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let c = settle(&resolve_top(&resolve_top(&c)));
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        c.object(hunter)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Ursapine: "{G}: Target creature gets +1/+1 until end of turn."
#[test]
fn ursapine_pumps_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[URSAPINE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ursa = s.find_on_battlefield(P0, &URSAPINE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ursa, "+1/+1");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            ursa,
            i,
            vec![Target::Object(ursa)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = resolve_top(
        &activate(
            &c,
            P0,
            ursa,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((c.power(ursa), c.toughness(ursa)), (Some(4), Some(4)));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(3)));
}

/// Vinelasher Kudzu: "Landfall — Whenever a land you control enters, put a +1/+1
/// counter on this creature."
#[test]
fn vinelasher_kudzu_grows_with_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[VINELASHER_KUDZU])
        .hand(P0, &[FOREST])
        .build();
    let kudzu = s.find_on_battlefield(P0, &VINELASHER_KUDZU).unwrap();
    let c = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(
        c.object(kudzu)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((c.power(kudzu), c.toughness(kudzu)), (Some(2), Some(2)));
}
