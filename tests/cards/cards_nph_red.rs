//! Behaviour tests for the red New Phyrexia (NPH) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Rage Extractor: "Whenever you cast a spell with {H} in its mana cost,
/// this artifact deals damage equal to that spell's mana value to any
/// target." Mutagenic Growth ({G/P}) triggers it for 1; Lightning Bolt
/// doesn't.
#[test]
fn rage_extractor_punishes_phyrexian_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_EXTRACTOR, GRIZZLY_BEARS])
        .hand(P0, &[MUTAGENIC_GROWTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no {{H}} in Lightning Bolt's cost");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    let s = cast(
        &s,
        P0,
        &MUTAGENIC_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "the spell's mana value");
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Act of Aggression: "({R/P} can be paid with either {R} or 2 life.) Gain
/// control of target creature an opponent controls until end of turn. Untap
/// that creature. It gains haste until end of turn."
#[test]
fn act_of_aggression_steals_untaps_and_hastes() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ACT_OF_AGGRESSION])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ACT_OF_AGGRESSION,
            vec![Target::Object(bears)],
            life_payment(2)
        )
        .is_err(),
        "only a creature an opponent controls"
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &ACT_OF_AGGRESSION,
        vec![Target::Object(giant)],
        life_payment(2),
    ));
    assert_eq!(c.player(P0).life, 16);
    let stolen = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(!c.object(stolen).unwrap().tapped);
    assert!(c.has_keyword(stolen, Keyword::Haste));
}

/// Artillerize: "As an additional cost to cast this spell, sacrifice an
/// artifact or creature. Artillerize deals 5 damage to any target."
#[test]
fn artillerize_sacrifices_for_five_damage() {
    let build = |permanent: OracleId| {
        Scenario::new()
            .battlefield(P0, &[permanent])
            .hand(P0, &[ARTILLERIZE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    for permanent in [SOL_RING, GRIZZLY_BEARS] {
        let s = build(permanent.clone());
        let id = s.find_on_battlefield(P0, &permanent).unwrap();
        let c = resolve_top(&cast(
            &s,
            P0,
            &ARTILLERIZE,
            vec![Target::Player(P1)],
            sacrificing(id),
        ));
        assert_eq!(c.player(P1).life, 15);
        assert!(c.find_on_battlefield(P0, &permanent).is_none());
    }
    // A land isn't an artifact or creature.
    let s = build(MOUNTAIN);
    let id = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ARTILLERIZE,
            vec![Target::Player(P1)],
            sacrificing(id)
        )
        .is_err()
    );
}

/// Chancellor of the Forge: "When this creature enters, create X 1/1 red
/// Phyrexian Goblin creature tokens with haste, where X is the number of
/// creatures you control." Ruling: it counts itself.
#[test]
fn chancellor_of_the_forge_makes_a_goblin_per_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHANCELLOR_OF_THE_FORGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &CHANCELLOR_OF_THE_FORGE,
        vec![],
        Payment::from_pool(),
    )));
    let goblins: Vec<ObjectId> = c
        .battlefield
        .iter()
        .copied()
        .filter(|id| c.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(goblins.len(), 2, "Bears and the Chancellor itself");
    for g in goblins {
        let ch = c.characteristics(g).unwrap();
        assert!(ch.has_subtype("Phyrexian") && ch.has_subtype("Goblin"));
        assert!(c.has_keyword(g, Keyword::Haste));
        assert_eq!((c.power(g), c.toughness(g)), (Some(1), Some(1)));
    }
}

/// Chancellor of the Forge: revealed from the opening hand, it makes a Goblin at
/// the beginning of the first upkeep.
#[test]
fn chancellor_of_the_forge_reveal_makes_a_goblin_at_the_first_upkeep() {
    let mut deck0: Vec<OracleId> = vec![CHANCELLOR_OF_THE_FORGE];
    deck0.extend(vec![MOUNTAIN; 20]);
    let deck1: Vec<OracleId> = vec![FOREST; 21];
    let g = Game::new(&deck0, &deck1);
    let chancellor = g.hand(P0, &CHANCELLOR_OF_THE_FORGE);
    let s = choose(&g.s, P0, vec![chancellor]);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    let tokens = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(tokens, 1);
}

/// Fallen Ferromancer: "Infect. {1}{R}, {T}: This creature deals 1 damage to
/// any target." (-1/-1 counter on a creature, poison on a player.)
#[test]
fn fallen_ferromancer_pings_with_infect_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FALLEN_FERROMANCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ferro = s.find_on_battlefield(P0, &FALLEN_FERROMANCER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ferro, "1 damage");
    let c = settle(
        &activate(
            &s,
            P0,
            ferro,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        c.object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    let c = settle(
        &activate(
            &s,
            P0,
            ferro,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).poison(), 1);
    assert_eq!(c.player(P1).life, 20);
}

/// Flameborn Viron is a vanilla 6/4.
#[test]
fn flameborn_viron_is_a_six_four() {
    let s = Scenario::new().battlefield(P0, &[FLAMEBORN_VIRON]).build();
    let id = s.find_on_battlefield(P0, &FLAMEBORN_VIRON).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(4)));
}

/// Furnace Scamp: "Whenever this creature deals combat damage to a player, you
/// may sacrifice it. If you do, this creature deals 3 damage to that player."
#[test]
fn furnace_scamp_sacrifices_for_three_more() {
    let s = Scenario::new().battlefield(P0, &[FURNACE_SCAMP]).build();
    let scamp = s.find_on_battlefield(P0, &FURNACE_SCAMP).unwrap();
    let c = resolve_top(&hit_unblocked(&s, scamp));
    let yes = settle(&choose(&c, P0, vec![scamp]));
    assert!(yes.find_on_battlefield(P0, &FURNACE_SCAMP).is_none());
    assert_eq!(yes.player(P1).life, 16);
    let no = settle(&choose(&c, P0, vec![]));
    assert!(no.find_on_battlefield(P0, &FURNACE_SCAMP).is_some());
    assert_eq!(no.player(P1).life, 19);
}

/// Geosurge: "Add {R}{R}{R}{R}{R}{R}{R}. Spend this mana only to cast artifact
/// or creature spells."
#[test]
fn geosurge_mana_pays_only_for_artifact_and_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[GEOSURGE, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let c = resolve_top(&cast(&s, P0, &GEOSURGE, vec![], Payment::from_pool()));
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 7);
    assert!(
        try_cast(
            &c,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "an instant can't use it"
    );
    assert!(try_cast(&c, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
}

/// Gut Shot: "({R/P} can be paid with either {R} or 2 life.) Gut Shot deals 1
/// damage to any target."
#[test]
fn gut_shot_pings_for_two_life() {
    let s = Scenario::new().hand(P0, &[GUT_SHOT]).build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GUT_SHOT,
        vec![Target::Player(P1)],
        life_payment(1),
    ));
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.player(P1).life, 19);
}

/// Invader Parasite: "Imprint — When this creature enters, exile target land.
/// Whenever a land an opponent controls with the same name as the exiled card
/// enters, this creature deals 2 damage to that player."
#[test]
fn invader_parasite_punishes_lands_with_the_exiled_name() {
    let build = |land: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[INVADER_PARASITE])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[land])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
        let c = resolve_top(&cast(
            &s,
            P0,
            &INVADER_PARASITE,
            vec![],
            Payment::from_pool(),
        ));
        let c = settle(&choose_targets(&c, P0, vec![Target::Object(mountain)]));
        assert!(c.find_on_battlefield(P1, &MOUNTAIN).is_none());
        advance_until(&c, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    let s = build(MOUNTAIN);
    let c = settle(&play_land(&s, P1, &MOUNTAIN));
    assert_eq!(c.player(P1).life, 18);
    let s = build(FOREST);
    let c = settle(&play_land(&s, P1, &FOREST));
    assert_eq!(c.player(P1).life, 20);
}

/// Moltensteel Dragon: "Flying. {R/P}: This creature gets +1/+0 until end of
/// turn." Paid with 2 life here.
#[test]
fn moltensteel_dragon_pumps_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTENSTEEL_DRAGON])
        .build();
    let dragon = s.find_on_battlefield(P0, &MOLTENSTEEL_DRAGON).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(
        s.characteristics(dragon)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let i = ability_index(&s, dragon, "gets +1/+0");
    let c = resolve_top(&activate(&s, P0, dragon, i, vec![], life_payment(1)).unwrap());
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.power(dragon), Some(5));
}

/// Ogre Menial: "Infect. {R}: This creature gets +1/+0 until end of turn."
#[test]
fn ogre_menial_pumps_and_poisons() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_MENIAL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ogre = s.find_on_battlefield(P0, &OGRE_MENIAL).unwrap();
    assert!(s.has_keyword(ogre, Keyword::Infect));
    let i = ability_index(&s, ogre, "gets +1/+0");
    let c = resolve_top(&activate(&s, P0, ogre, i, vec![], Payment::from_pool()).unwrap());
    let c = resolve_top(&activate(&c, P0, ogre, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.power(ogre), Some(2));
}

/// Priest of Urabrask: "When this creature enters, add {R}{R}{R}." (A triggered
/// ability, not a mana ability.)
#[test]
fn priest_of_urabrask_adds_three_red() {
    let s = Scenario::new()
        .hand(P0, &[PRIEST_OF_URABRASK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PRIEST_OF_URABRASK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(c.stack.len(), 1, "the trigger uses the stack");
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 0);
    let c = resolve_top(&c);
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Razor Swine: "First strike. Infect."
#[test]
fn razor_swine_has_first_strike_and_infect() {
    let s = Scenario::new().battlefield(P0, &[RAZOR_SWINE]).build();
    let id = s.find_on_battlefield(P0, &RAZOR_SWINE).unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike) && s.has_keyword(id, Keyword::Infect));
    assert_eq!(hit_unblocked(&s, id).player(P1).poison(), 2);
}

/// Ruthless Invasion: "Nonartifact creatures can't block this turn." Artifact
/// creatures still can.
#[test]
fn ruthless_invasion_stops_nonartifact_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, MYR_SIRE])
        .hand(P0, &[RUTHLESS_INVASION])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let sire = s.find_on_battlefield(P1, &MYR_SIRE).unwrap();
    let c = resolve_top(&cast(&s, P0, &RUTHLESS_INVASION, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    let a = attack(&to_declare_attackers(&c), P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(sire, bears)]).is_ok());
}

/// Scrapyard Salvo: "deals damage to target player or planeswalker equal to the
/// number of artifact cards in your graveyard."
#[test]
fn scrapyard_salvo_counts_your_artifact_cards() {
    let s = Scenario::new()
        .hand(P0, &[SCRAPYARD_SALVO])
        .graveyard(P0, &[SOL_RING, VIRIDIAN_CLAW, GRIZZLY_BEARS])
        .graveyard(P1, &[FLAYER_HUSK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SCRAPYARD_SALVO,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 18);
}

/// Slag Fiend: "power and toughness are each equal to the number of artifact
/// cards in all graveyards."
#[test]
fn slag_fiend_counts_artifact_cards_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAG_FIEND])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[FLAYER_HUSK, VIRIDIAN_CLAW])
        .build();
    let fiend = s.find_on_battlefield(P0, &SLAG_FIEND).unwrap();
    assert_eq!((s.power(fiend), s.toughness(fiend)), (Some(3), Some(3)));
    let empty = Scenario::new().battlefield(P0, &[SLAG_FIEND]).build();
    let after = act(&empty, GameAction::pass(P0));
    assert!(after.find_on_battlefield(P0, &SLAG_FIEND).is_none(), "0/0");
}

/// Slash Panther: a 4/2 artifact creature with haste.
#[test]
fn slash_panther_has_haste() {
    let s = Scenario::new()
        .hand(P0, &[SLASH_PANTHER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(&s, P0, &SLASH_PANTHER, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    let id = c.find_on_battlefield(P0, &SLASH_PANTHER).unwrap();
    assert!(c.has_keyword(id, Keyword::Haste));
    assert!(c.characteristics(id).unwrap().has_type(CardType::Artifact));
    assert_eq!((c.power(id), c.toughness(id)), (Some(4), Some(2)));
}

/// Tormentor Exarch: "choose one — Target creature gets +2/+0 until end of
/// turn; or target creature gets -0/-2 until end of turn."
#[test]
fn tormentor_exarch_pumps_or_shrinks() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TORMENTOR_EXARCH])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &TORMENTOR_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert_eq!(c.power(bears), Some(4));
    let s = build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &TORMENTOR_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 1);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(
        c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2/2 gets -0/-2"
    );
}

/// Urabrask the Hidden: "Creatures you control have haste. Creatures your
/// opponents control enter tapped." Ruling: it gives itself haste.
#[test]
fn urabrask_gives_haste_and_taps_opposing_arrivals() {
    let s = Scenario::new()
        .battlefield(P0, &[URABRASK_THE_HIDDEN, GRIZZLY_BEARS])
        .active_player(P1)
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let urabrask = s.find_on_battlefield(P0, &URABRASK_THE_HIDDEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(urabrask, Keyword::Haste));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let c = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    let giant = c.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(c.object(giant).unwrap().tapped, "enters tapped");
    assert!(!c.has_keyword(giant, Keyword::Haste));
    // Your own creatures enter untapped.
    let s = Scenario::new()
        .battlefield(P0, &[URABRASK_THE_HIDDEN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!c.object(bears).unwrap().tapped);
}

/// Victorious Destruction: "Destroy target artifact or land. Its controller
/// loses 1 life."
#[test]
fn victorious_destruction_destroys_and_drains_the_controller() {
    for target in [SOL_RING, FOREST] {
        let s = Scenario::new()
            .battlefield(P1, &[target.clone(), GRIZZLY_BEARS])
            .hand(P0, &[VICTORIOUS_DESTRUCTION])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let id = s.find_on_battlefield(P1, &target).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &VICTORIOUS_DESTRUCTION,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err()
        );
        let c = resolve_top(&cast(
            &s,
            P0,
            &VICTORIOUS_DESTRUCTION,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert!(c.find_on_battlefield(P1, &target).is_none());
        assert_eq!(c.player(P1).life, 19);
        assert_eq!(c.player(P0).life, 20);
    }
}

/// Vulshok Refugee: "Protection from red."
#[test]
fn vulshok_refugee_has_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P0, &[VULSHOK_REFUGEE])
        .hand(P1, &[SHOCK, DISMEMBER])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let refugee = s.find_on_battlefield(P0, &VULSHOK_REFUGEE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(refugee)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &DISMEMBER,
            vec![Target::Object(refugee)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Whipflare: "Whipflare deals 2 damage to each nonartifact creature."
#[test]
fn whipflare_spares_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MYR_SIRE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WHIPFLARE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &WHIPFLARE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P0, &MYR_SIRE).is_some());
    let giant = c.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(c.object(giant).unwrap().damage, 2);
}

/// Bludgeon Brawl: "Each noncreature, non-Equipment artifact is an Equipment
/// with equip {X} and 'Equipped creature gets +X/+0,' where X is that
/// artifact's mana value."
#[test]
fn bludgeon_brawl_turns_artifacts_into_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BLUDGEON_BRAWL, SOL_RING, GRIZZLY_BEARS, MYR_SIRE])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sire = s.find_on_battlefield(P0, &MYR_SIRE).unwrap();
    let theirs = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(s.characteristics(ring).unwrap().has_subtype("Equipment"));
    // An artifact creature isn't affected.
    assert!(!s.characteristics(sire).unwrap().has_subtype("Equipment"));
    // An opponent's artifact is.
    assert!(s.characteristics(theirs).unwrap().has_subtype("Equipment"));
    let equip = s
        .abilities_of(ring)
        .iter()
        .position(|a| matches!(a, Ability::EquipWith(_)))
        .expect("an equip ability");
    let c = settle(
        &activate(
            &s,
            P0,
            ring,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.object(ring).unwrap().attached_to, Some(bears));
    assert_eq!(c.power(bears), Some(3), "+1/+0 for mana value 1");
}

/// Bludgeon Brawl: an Equipment that's already an Equipment (Viridian Claw)
/// keeps just its own equip ability and bonuses.
#[test]
fn bludgeon_brawl_leaves_real_equipment_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[BLUDGEON_BRAWL, VIRIDIAN_CLAW])
        .build();
    let claw = s.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    let equips = s
        .abilities_of(claw)
        .iter()
        .filter(|a| matches!(a, Ability::Equip(_) | Ability::EquipWith(_)))
        .count();
    assert_eq!(equips, 1);
}

/// Bludgeon Brawl ruling: an artifact it made an Equipment that becomes a
/// creature (Tezzeret, Agent of Bolas's −1) stops being an Equipment and
/// becomes unattached, staying on the battlefield (rules 704.5p, 301.5c).
#[test]
fn bludgeon_brawl_equipment_falls_off_when_animated() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BLUDGEON_BRAWL, GRIZZLY_BEARS, TEZZERET_AGENT_OF_BOLAS],
        )
        .attached(P0, &SOL_RING, P0, &GRIZZLY_BEARS)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tez = s.find_on_battlefield(P0, &TEZZERET_AGENT_OF_BOLAS).unwrap();
    assert_eq!(s.power(bears), Some(3), "+1/+0 while equipped");
    let s = settle(
        &activate(
            &s,
            P0,
            tez,
            1,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    let ring = s.object(ring).expect("still on the battlefield");
    assert_eq!(ring.attached_to, None);
    assert!(!s.characteristics(ring.id).unwrap().has_subtype("Equipment"));
    assert_eq!(s.power(ring.id), Some(5));
    assert_eq!(s.power(bears), Some(2));
}

/// Bludgeon Brawl ruling: when Bludgeon Brawl leaves the battlefield, the
/// artifacts stop being Equipment and become unattached (704.5p).
#[test]
fn bludgeon_brawl_equipment_falls_off_when_brawl_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[BLUDGEON_BRAWL, GRIZZLY_BEARS])
        .attached(P0, &SOL_RING, P0, &GRIZZLY_BEARS)
        .hand(P1, &[NATURALIZE])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let brawl = s.find_on_battlefield(P0, &BLUDGEON_BRAWL).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P1,
        &NATURALIZE,
        vec![Target::Object(brawl)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(ring).expect("on the battlefield").attached_to,
        None
    );
}
