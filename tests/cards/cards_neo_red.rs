//! Kamigawa: Neon Dynasty, red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The power and toughness of a plain Bear Cub, to compare with.
fn bear_cub_pt() -> (i32, i32) {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    (s.power(bear).unwrap(), s.toughness(bear).unwrap())
}

/// Bronzeplate Boar: the equipped creature gets +3/+2 and has trample.
#[test]
fn bronzeplate_boar_gives_plus_three_plus_two_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BRONZEPLATE_BOAR, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 3), Some(t + 2))
    );
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Lizard Blades: double strike on its own and for the equipped creature.
#[test]
fn lizard_blades_gives_double_strike() {
    let s = Scenario::new().battlefield(P0, &[LIZARD_BLADES]).build();
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    assert!(s.has_keyword(blades, Keyword::DoubleStrike));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LIZARD_BLADES, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

/// Ogre-Head Helm: +2/+2; when the equipped creature deals combat damage
/// to a player, you may sacrifice it (the creature, per the ruling) to
/// discard your hand and draw three cards.
#[test]
fn ogre_head_helm_sacrifices_the_creature_to_refill_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &OGRE_HEAD_HELM, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 2), Some(t + 2))
    );
    let asked = resolve_top(&hit_unblocked(&s, bear));
    // Decline: nothing happens.
    let declined = choose(&asked, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(declined.player(P0).hand.len(), 1);
    // Sacrifice the equipped creature.
    let s = choose(&asked, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &OGRE_HEAD_HELM).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Rabbit Battery: the equipped creature gets +1/+1 and has haste.
#[test]
fn rabbit_battery_gives_plus_one_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &RABBIT_BATTERY, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 1), Some(t + 1))
    );
    assert!(s.has_keyword(bear, Keyword::Haste));
}

/// Simian Sling: when the equipped creature becomes blocked, it deals 1
/// damage to the defending player.
#[test]
fn simian_sling_pings_the_defending_player_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SIMIAN_SLING, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let (p, _) = bear_cub_pt();
    assert_eq!(s.power(bear), Some(p + 1));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, blocker, bear);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Crackling Emergence: the enchanted land is a 3/3 red Spirit creature
/// with haste, still a land; destroying it sacrifices the Aura instead.
#[test]
fn crackling_emergence_animates_the_land_and_saves_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[CRACKLING_EMERGENCE])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRACKLING_EMERGENCE,
        vec![Target::Object(forest)],
        Payment::tap(&lands),
    ));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Spirit") && c.has_subtype("Forest"));
    assert_eq!(c.colors, vec![Color::Red]);
    assert!(s.has_keyword(forest, Keyword::Haste));
}

/// March of Reckless Joy: "Exile the top X cards of your library. You may
/// play up to two of those cards until the end of your next turn."
#[test]
fn march_of_reckless_joy_exiles_x_and_lets_you_play_them() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_RECKLESS_JOY])
        .library(P0, &[SHOCK, MOUNTAIN, OPT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MARCH_OF_RECKLESS_JOY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let shock = exiled(&s, &SHOCK);
    let mountain = exiled(&s, &MOUNTAIN);
    assert!(find_in_library(&s, P0, &OPT).is_some(), "only two");
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Explosive Singularity: "you may tap any number of untapped creatures you
/// control. This spell costs {1} less to cast for each creature tapped this
/// way. Explosive Singularity deals 10 damage to any target."
#[test]
fn explosive_singularity_costs_less_for_each_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_SINGULARITY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 7)
        .build();
    let tapped: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let target = vec![Target::Object(angel)];
    // Ten mana with seven in the pool: not without tapping.
    assert!(
        try_cast(
            &s,
            P0,
            &EXPLOSIVE_SINGULARITY,
            target.clone(),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_SINGULARITY,
        target,
        Payment {
            additional: vec![AdditionalCost::Tap(tapped.clone())],
            ..Payment::from_pool()
        },
    ));
    assert!(tapped.iter().all(|c| s.object(*c).unwrap().tapped));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Resolves the stack until something needs an answer.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The permanents named `name` that `player` controls.
fn named_permanents(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// A +1/+1 counter makes a creature modified (rule 700.9).
fn with_counter(s: Scenario, player: PlayerId, card: &OracleId) -> Scenario {
    s.counters(player, card, CounterKind::PlusOnePlusOne, 1)
}

/// Akki Ember-Keeper: a nontoken modified creature you control dying makes
/// a Spirit; an unmodified one, a modified token, or an opponent's doesn't.
#[test]
fn akki_ember_keeper_makes_a_spirit_when_a_modified_creature_dies() {
    let build = |modified: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[AKKI_EMBER_KEEPER, BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        if modified {
            with_counter(s, P0, &BEAR_CUB).build()
        } else {
            s.build()
        }
    };
    let bolt_the_bear = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        settle(&resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )))
    };
    let s = bolt_the_bear(&build(true));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(named_permanents(&s, P0, "Spirit Token").len(), 1);
    let s = bolt_the_bear(&build(false));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(named_permanents(&s, P0, "Spirit Token").is_empty());
}

/// Akki Ember-Keeper: "nontoken": a modified token dying makes nothing.
#[test]
fn akki_ember_keeper_ignores_modified_tokens() {
    let spirit =
        mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::SPIRIT_1_1_COLORLESS)
            .unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[AKKI_EMBER_KEEPER])
        .permanent(P0, spirit)
        .counters(
            P0,
            &mtg_engine::cards::token_ids::SPIRIT_1_1_COLORLESS,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let token = named_permanents(&s, P0, "Spirit Token")[0];
    assert_eq!(s.power(token), Some(2), "modified by its counter");
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    )));
    assert!(
        named_permanents(&s, P0, "Spirit Token").is_empty(),
        "it died"
    );
    assert!(s.stack.is_empty());
}

/// Akki Ronin: when a Samurai or Warrior you control attacks alone, you
/// may discard a card; if you do, draw a card.
#[test]
fn akki_ronin_loots_when_it_attacks_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AKKI_RONIN])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let ronin = s.find_on_battlefield(P0, &AKKI_RONIN).unwrap();
    let asked = settle(&attack(&s, P0, &[ronin], P1));
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&asked, P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    let no = choose(&asked, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
}

/// Akki Ronin: not when it attacks with another creature, nor when a
/// non-Samurai non-Warrior attacks alone.
#[test]
fn akki_ronin_needs_a_lone_samurai_or_warrior() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AKKI_RONIN, BEAR_CUB])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let ronin = s.find_on_battlefield(P0, &AKKI_RONIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(attack(&s, P0, &[ronin, bear], P1).stack.is_empty());
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
}

/// Akki War Paint: +2/+1 for an enchanted creature.
#[test]
fn akki_war_paint_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &AKKI_WAR_PAINT, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 2), Some(t + 1))
    );
}

/// Akki War Paint: an enchanted noncreature artifact is no creature and
/// gets nothing.
#[test]
fn akki_war_paint_does_nothing_for_a_noncreature_artifact() {
    let rock = OracleId::new("test-neo-red-rock");
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::artifact(rock.clone(), "Test Rock", "{0}"),
        )
        .attached(P0, &AKKI_WAR_PAINT, P0, &rock)
        .build();
    let rock = s.find_on_battlefield(P0, &rock).unwrap();
    assert!(!s.is_creature(rock));
    assert_eq!(s.power(rock), None);
    let war_paint = s.find_on_battlefield(P0, &AKKI_WAR_PAINT).unwrap();
    assert_eq!(s.object(war_paint).unwrap().attached_to, Some(rock));
}

/// Ambitious Assault: creatures you control get +2/+0; with a modified
/// creature, draw a card.
#[test]
fn ambitious_assault_draws_only_with_a_modified_creature() {
    let build = |modified: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[AMBITIOUS_ASSAULT])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Red, 3);
        if modified {
            with_counter(s, P0, &BEAR_CUB).build()
        } else {
            s.build()
        }
    };
    let cast_it = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &AMBITIOUS_ASSAULT,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = build(true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let before = s.power(bears).unwrap();
    let s = cast_it(&s);
    assert_eq!(s.power(bears), Some(before + 2));
    assert_eq!(s.power(theirs), Some(before), "only your creatures");
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = cast_it(&build(false));
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
}

/// Explosive Entry: destroy up to one artifact and put a +1/+1 counter on
/// up to one creature, each target optional.
#[test]
fn explosive_entry_destroys_an_artifact_and_adds_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LIZARD_BLADES])
        .hand(P0, &[EXPLOSIVE_ENTRY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blades = s.find_on_battlefield(P1, &LIZARD_BLADES).unwrap();
    let (p, _) = bear_cub_pt();
    let both = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_ENTRY,
        vec![Target::Object(blades), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(both.find_on_battlefield(P1, &LIZARD_BLADES).is_none());
    assert_eq!(both.power(bear), Some(p + 1));
    let only_counter = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_ENTRY,
        vec![Target::Unchosen, Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        only_counter
            .find_on_battlefield(P1, &LIZARD_BLADES)
            .is_some()
    );
    assert_eq!(only_counter.power(bear), Some(p + 1));
    let only_artifact = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_ENTRY,
        vec![Target::Object(blades)],
        Payment::from_pool(),
    ));
    assert!(
        only_artifact
            .find_on_battlefield(P1, &LIZARD_BLADES)
            .is_none()
    );
    assert_eq!(only_artifact.power(bear), Some(p));
    // A creature isn't an artifact target.
    assert!(
        try_cast(
            &s,
            P0,
            &EXPLOSIVE_ENTRY,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Flame Discharge: X damage, X plus 2 if you controlled a modified creature
/// as you cast it.
#[test]
fn flame_discharge_deals_two_more_with_a_modified_creature() {
    let build = |modified: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[FLAME_DISCHARGE])
            .mana(P0, ManaType::Red, 2);
        if modified {
            with_counter(s, P0, &BEAR_CUB).build()
        } else {
            s.build()
        }
    };
    let discharge = |s: &GameState| {
        let target = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        resolve_top(&cast_x(
            s,
            P0,
            &FLAME_DISCHARGE,
            vec![Target::Object(target)],
            1,
            Payment::from_pool(),
        ))
    };
    let s = discharge(&build(true));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "3 damage"
    );
    let s = discharge(&build(false));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "1 damage"
    );
}

/// Kami's Flare: 3 damage to the creature, and 2 to its controller only if
/// you control a modified creature.
#[test]
fn kamis_flare_hits_the_controller_with_a_modified_creature() {
    let build = |modified: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[KAMIS_FLARE])
            .mana(P0, ManaType::Red, 2);
        if modified {
            with_counter(s, P0, &BEAR_CUB).build()
        } else {
            s.build()
        }
    };
    let flare = |s: &GameState| {
        let target = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        resolve_top(&cast(
            s,
            P0,
            &KAMIS_FLARE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let s = flare(&build(true));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
    let s = flare(&build(false));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Seismic Wave: 2 damage to any target and 1 damage to each nonartifact
/// creature the target opponent controls.
#[test]
fn seismic_wave_pings_the_opponents_nonartifact_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES, UNSTOPPABLE_OGRE])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[SEISMIC_WAVE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_WAVE,
        vec![Target::Player(P1), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(
        s.find_on_battlefield(P1, &UNSTOPPABLE_OGRE).is_some(),
        "an artifact"
    );
    assert!(
        s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some(),
        "not yours"
    );
}

/// Seismic Wave: the 2 damage may go to a creature.
#[test]
fn seismic_wave_may_target_a_creature_with_its_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SEISMIC_WAVE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_WAVE,
        vec![Target::Object(theirs), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Voltage Surge: 2 damage, or 4 if you sacrificed an artifact as an
/// additional cost.
#[test]
fn voltage_surge_deals_four_when_you_sacrifice_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[LIZARD_BLADES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VOLTAGE_SURGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &VOLTAGE_SURGE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(plain.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(plain.find_on_battlefield(P0, &LIZARD_BLADES).is_some());
    let sacrificed = resolve_top(&cast(
        &s,
        P0,
        &VOLTAGE_SURGE,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![
                AdditionalCost::OptionalCost,
                AdditionalCost::Sacrifice(blades),
            ],
            ..Payment::from_pool()
        },
    ));
    assert!(sacrificed.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(sacrificed.find_in_graveyard(P0, &LIZARD_BLADES).is_some());
}

/// A charge counter (Dragonspark Reactor).
fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

/// A plain {0} artifact, for entering-artifact triggers and artifact cards.
fn test_rock() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-neo-red-rock"), "Test Rock", "{0}")
}

fn test_rock_id() -> OracleId {
    OracleId::new("test-neo-red-rock")
}

/// Atsushi: when it dies, choose one: exile the top two cards to play them
/// until the end of your next turn, or three Treasures.
#[test]
fn atsushi_dies_and_you_pick_cards_or_treasures() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ATSUSHI_THE_BLAZING_SKY])
            .hand(P0, &[LIGHTNING_BOLT, SHOCK])
            .library(P0, &[MOUNTAIN, FOREST, ISLAND])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let kill = |s: &GameState| {
        let atsushi = s.find_on_battlefield(P0, &ATSUSHI_THE_BLAZING_SKY).unwrap();
        assert_eq!(s.power(atsushi), Some(4));
        assert!(s.has_keyword(atsushi, Keyword::Flying));
        assert!(s.has_keyword(atsushi, Keyword::Trample));
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(atsushi)],
            Payment::from_pool(),
        ));
        resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(atsushi)],
            Payment::from_pool(),
        ))
    };
    let s = kill(&build());
    assert!(s.find_in_graveyard(P0, &ATSUSHI_THE_BLAZING_SKY).is_some());
    let cards = settle(&option(&s, P0, 0));
    assert_eq!(cards.exile.len(), 2);
    assert_eq!(cards.player(P0).library.len(), 1);
    let mountain = exiled(&cards, &MOUNTAIN);
    let played = act(&cards, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let treasures = settle(&option(&s, P0, 1));
    assert_eq!(named_permanents(&treasures, P0, "Treasure Token").len(), 3);
    assert!(treasures.exile.is_empty());
}

/// Dragonspark Reactor: it and every other artifact you control entering
/// add a charge counter; an opponent's artifact doesn't.
#[test]
fn dragonspark_reactor_counts_artifacts_entering() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONSPARK_REACTOR])
        .card_in_hand(P0, test_rock())
        .card_in_hand(P1, test_rock())
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DRAGONSPARK_REACTOR,
        vec![],
        Payment::from_pool(),
    )));
    let reactor = s.find_on_battlefield(P0, &DRAGONSPARK_REACTOR).unwrap();
    assert_eq!(s.object(reactor).unwrap().counter(&charge()), 1, "itself");
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &test_rock_id(),
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.object(reactor).unwrap().counter(&charge()), 2);
}

/// Dragonspark Reactor: an artifact an opponent controls entering adds no
/// charge counter.
#[test]
fn dragonspark_reactor_ignores_opponents_artifacts() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DRAGONSPARK_REACTOR])
        .card_in_hand(P1, test_rock())
        .build();
    let reactor = s.find_on_battlefield(P0, &DRAGONSPARK_REACTOR).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &test_rock_id(),
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P1, &test_rock_id()).is_some());
    assert_eq!(s.object(reactor).unwrap().counter(&charge()), 0);
}

/// Dragonspark Reactor: {4}, sacrifice it: damage equal to its charge
/// counters to target player and that much to up to one target creature.
#[test]
fn dragonspark_reactor_deals_its_counters_as_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSPARK_REACTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &DRAGONSPARK_REACTOR, charge(), 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let reactor = s.find_on_battlefield(P0, &DRAGONSPARK_REACTOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, reactor, "Sacrifice this artifact");
    let both = resolve_top(
        &activate(
            &s,
            P0,
            reactor,
            i,
            vec![Target::Player(P1), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(both.player(P1).life, 17);
    assert!(both.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_graveyard(P0, &DRAGONSPARK_REACTOR).is_some());
    let player_only = resolve_top(
        &activate(
            &s,
            P0,
            reactor,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(player_only.player(P1).life, 17);
    assert!(
        player_only
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
}

/// Experimental Synthesizer: entering and leaving each exile the top card
/// to play this turn; {2}{R}, sacrifice makes a 2/2 Samurai (sorcery speed).
#[test]
fn experimental_synthesizer_exiles_on_entering_and_leaving() {
    let s = Scenario::new()
        .hand(P0, &[EXPERIMENTAL_SYNTHESIZER])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &EXPERIMENTAL_SYNTHESIZER,
        vec![],
        Payment::from_pool(),
    )));
    let mountain = exiled(&s, &MOUNTAIN);
    let played = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let synth = s
        .find_on_battlefield(P0, &EXPERIMENTAL_SYNTHESIZER)
        .unwrap();
    let i = ability_index(&s, synth, "Samurai");
    let s = settle(&resolve_top(
        &activate(&s, P0, synth, i, vec![], Payment::from_pool()).unwrap(),
    ));
    let samurai = named_permanents(&s, P0, "Samurai Token");
    assert_eq!(samurai.len(), 1);
    assert_eq!(
        (s.power(samurai[0]), s.toughness(samurai[0])),
        (Some(2), Some(2))
    );
    assert!(s.has_keyword(samurai[0], Keyword::Vigilance));
    // Leaving the battlefield exiled the next card.
    let forest = exiled(&s, &FOREST);
    assert!(s.object(forest).is_some());
    assert!(s.player(P0).library.is_empty());
}

/// Gift of Wrath: +2/+2 and menace for an enchanted creature; when it
/// leaves, a 2/2 Spirit with menace.
#[test]
fn gift_of_wrath_pumps_and_leaves_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GIFT_OF_WRATH, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 2), Some(t + 2))
    );
    assert!(s.has_keyword(bear, Keyword::Menace));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GIFT_OF_WRATH).is_some());
    let spirits = named_permanents(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
    assert!(s.has_keyword(spirits[0], Keyword::Menace));
}

/// Gift of Wrath: on a noncreature artifact it gives nothing, but still
/// leaves a Spirit when it leaves the battlefield.
#[test]
fn gift_of_wrath_on_a_noncreature_artifact_gives_nothing() {
    let s = Scenario::new()
        .permanent(P0, test_rock())
        .attached(P0, &GIFT_OF_WRATH, P0, &test_rock_id())
        .build();
    let rock = s.find_on_battlefield(P0, &test_rock_id()).unwrap();
    assert!(!s.is_creature(rock));
    assert!(!s.has_keyword(rock, Keyword::Menace));
}

/// Go-Shintai of Ancient Wars: at your end step, pay {1} and it deals X
/// damage to target player or planeswalker (X = Shrines you control).
#[test]
fn go_shintai_of_ancient_wars_pays_to_burn_for_each_shrine() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(
            P0,
            &[GO_SHINTAI_OF_ANCIENT_WARS, SANCTUM_OF_STONE_FANGS, MOUNTAIN],
        )
        .unknown_library(P0, 3)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let asked = through_end_step(&s);
    let paid = pay(&asked, P0, Some(Payment::tap(&[mountain])));
    let paid = settle(&choose_targets(&paid, P0, vec![Target::Player(P1)]));
    assert_eq!(paid.player(P1).life, 18, "two Shrines");
    let declined = settle(&pay(&asked, P0, None));
    assert_eq!(declined.player(P1).life, 20);
    // First strike on the creature itself.
    let shintai = s
        .find_on_battlefield(P0, &GO_SHINTAI_OF_ANCIENT_WARS)
        .unwrap();
    assert!(s.has_keyword(shintai, Keyword::FirstStrike));
}

/// Goro-Goro: {R}: creatures you control gain haste until end of turn.
#[test]
fn goro_goro_gives_your_creatures_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GORO_GORO_DISCIPLE_OF_RYUSEI, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goro = s
        .find_on_battlefield(P0, &GORO_GORO_DISCIPLE_OF_RYUSEI)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, goro, "gain haste");
    let s = resolve_top(&activate(&s, P0, goro, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(goro, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

/// Goro-Goro: {3}{R}{R}: a 5/5 flying Dragon Spirit, only while you control
/// an attacking modified creature.
#[test]
fn goro_goro_makes_a_dragon_only_with_an_attacking_modified_creature() {
    let build = |modified: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GORO_GORO_DISCIPLE_OF_RYUSEI, BEAR_CUB])
            .mana(P0, ManaType::Red, 5);
        if modified {
            with_counter(s, P0, &BEAR_CUB).build()
        } else {
            s.build()
        }
    };
    let s = build(true);
    let goro = s
        .find_on_battlefield(P0, &GORO_GORO_DISCIPLE_OF_RYUSEI)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, goro, "Dragon Spirit");
    // Modified but not attacking.
    assert!(activate(&s, P0, goro, i, vec![], Payment::from_pool()).is_err());
    let attacking = attack(&s, P0, &[bear], P1);
    let attacking = settle(&resolve_top(
        &activate(&attacking, P0, goro, i, vec![], Payment::from_pool()).unwrap(),
    ));
    let dragons = named_permanents(&attacking, P0, "Dragon Spirit Token");
    assert_eq!(dragons.len(), 1);
    assert_eq!(
        (attacking.power(dragons[0]), attacking.toughness(dragons[0])),
        (Some(5), Some(5))
    );
    assert!(attacking.has_keyword(dragons[0], Keyword::Flying));
    // Attacking but not modified.
    let s = build(false);
    let goro = s
        .find_on_battlefield(P0, &GORO_GORO_DISCIPLE_OF_RYUSEI)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(activate(&s, P0, goro, i, vec![], Payment::from_pool()).is_err());
}

/// Heiko Yamazaki: when a Samurai or Warrior attacks alone, you may cast
/// target artifact card from your graveyard this turn.
#[test]
fn heiko_yamazaki_casts_an_artifact_from_the_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEIKO_YAMAZAKI_THE_GENERAL])
        .card_in_graveyard(P0, test_rock())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let heiko = s
        .find_on_battlefield(P0, &HEIKO_YAMAZAKI_THE_GENERAL)
        .unwrap();
    let rock = s.find_in_graveyard(P0, &test_rock_id()).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(heiko, Keyword::Trample));
    let s = attack(&s, P0, &[heiko], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(rock)]));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let rock = s.find_in_graveyard(P0, &test_rock_id()).unwrap();
    let s = resolve_top(&cast_from(&s, P0, rock, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &test_rock_id()).is_some());
}

/// An artifact card with the given mana value.
fn rock_costing(n: u32) -> CardDefinition {
    CardDefinition::artifact(
        OracleId::new(format!("test-neo-red-rock-{n}")),
        &format!("Test Rock {n}"),
        &format!("{{{n}}}"),
    )
}

fn rock_costing_id(n: u32) -> OracleId {
    OracleId::new(format!("test-neo-red-rock-{n}"))
}

/// Invoke Calamity: cast up to two instants and sorceries with total mana
/// value 6 or less from your graveyard and/or hand free; they're exiled
/// instead of going to the graveyard, and so is Invoke Calamity.
#[test]
fn invoke_calamity_casts_two_spells_free_and_exiles_them() {
    let s = Scenario::new()
        .hand(P0, &[INVOKE_CALAMITY, SHOCK])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_CALAMITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let mut s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 15, "3 and 2 damage");
    // They were exiled rather than put into the graveyard, and so was
    // Invoke Calamity.
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    assert!(s.find_in_graveyard(P0, &INVOKE_CALAMITY).is_none());
    assert!(s.exile.len() >= 3, "{} cards exiled", s.exile.len());
}

/// Invoke Calamity: the total mana value of the chosen spells is capped at 6,
/// and only instants and sorceries qualify.
#[test]
fn invoke_calamity_refuses_a_total_over_six() {
    let s = Scenario::new()
        .hand(P0, &[INVOKE_CALAMITY, GRIZZLY_BEARS])
        .graveyard(P0, &[EXPLOSIVE_SINGULARITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let singularity = s.find_in_graveyard(P0, &EXPLOSIVE_SINGULARITY).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_CALAMITY,
        vec![],
        Payment::from_pool(),
    ));
    let attempt = |id: ObjectId| cast_from(&s, P0, id, vec![Target::Player(P1)], free());
    assert!(attempt(singularity).is_err(), "mana value over 6");
    assert!(attempt(bears).is_err(), "not an instant or sorcery");
    assert!(attempt(bolt).is_ok());
}

/// Ironhoof Boar: trample and haste; channel gives a creature +3/+1 and
/// trample until end of turn.
#[test]
fn ironhoof_boar_channels_a_pump() {
    let s = Scenario::new()
        .hand(P0, &[IRONHOOF_BOAR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let boar = s.find_in_hand(P0, &IRONHOOF_BOAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (p, t) = bear_cub_pt();
    let i = ability_index(&s, boar, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boar,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(p + 3), Some(t + 1))
    );
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.find_in_graveyard(P0, &IRONHOOF_BOAR).is_some());
    // On the battlefield it is a 5/4 with trample and haste.
    let s = Scenario::new().battlefield(P0, &[IRONHOOF_BOAR]).build();
    let boar = s.find_on_battlefield(P0, &IRONHOOF_BOAR).unwrap();
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(5), Some(4)));
    assert!(s.has_keyword(boar, Keyword::Trample) && s.has_keyword(boar, Keyword::Haste));
}

/// Kami of Industry: when it enters, return an artifact card with mana value
/// 3 or less from your graveyard; it gains haste and is sacrificed at the
/// beginning of the next end step.
#[test]
fn kami_of_industry_returns_an_artifact_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[KAMI_OF_INDUSTRY])
        .card_in_graveyard(P0, rock_costing(3))
        .card_in_graveyard(P0, rock_costing(4))
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let small = s.find_in_graveyard(P0, &rock_costing_id(3)).unwrap();
    let big = s.find_in_graveyard(P0, &rock_costing_id(4)).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAMI_OF_INDUSTRY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Mana value 4 is too much.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(big)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(small)]));
    let rock = s.find_on_battlefield(P0, &rock_costing_id(3)).unwrap();
    assert!(s.has_keyword(rock, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &rock_costing_id(3)).is_some());
    assert!(s.find_on_battlefield(P0, &rock_costing_id(3)).is_none());
}

/// Kami of Industry (rule 701.21a): "sacrifice it" is the trigger's
/// controller's; an artifact given away before the end step stays.
#[test]
fn kami_of_industry_cant_sacrifice_an_artifact_given_away() {
    let s = Scenario::new()
        .hand(P0, &[KAMI_OF_INDUSTRY])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .card_in_graveyard(P0, rock_costing(3))
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let small = s.find_in_graveyard(P0, &rock_costing_id(3)).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAMI_OF_INDUSTRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(small)]));
    let rock = s.find_on_battlefield(P0, &rock_costing_id(3)).unwrap();
    let s = give_away(&s, P0, rock);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &rock_costing_id(3)).is_some());
}

/// Peerless Samurai: attacking alone makes the next spell cost {1} less
/// (only the next one).
#[test]
fn peerless_samurai_discounts_the_next_spell_after_attacking_alone() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PEERLESS_SAMURAI, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[KAMIS_FLARE, KAMIS_FLARE])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let samurai = s.find_on_battlefield(P0, &PEERLESS_SAMURAI).unwrap();
    assert!(s.has_keyword(samurai, Keyword::Menace));
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let flare = |s: &GameState| {
        try_cast(
            s,
            P0,
            &KAMIS_FLARE,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
    };
    // No attack yet: {1}{R} with one mana is refused.
    assert!(flare(&s).is_err());
    let s = resolve_top(&attack(&s, P0, &[samurai], P1));
    let s = flare(&s).expect("costs {R} now");
    // The next spell only: another Flare isn't discounted.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    assert!(flare(&s).is_err());
    // Attacking with another creature too doesn't trigger it.
    let s = build();
    let samurai = s.find_on_battlefield(P0, &PEERLESS_SAMURAI).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[samurai, bear], P1);
    assert!(s.stack.is_empty());
    assert!(flare(&s).is_err());
}

/// Reinforced Ronin: haste; returns to its owner's hand at your end step;
/// channel draws a card.
#[test]
fn reinforced_ronin_returns_to_hand_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[REINFORCED_RONIN])
        .unknown_library(P0, 3)
        .build();
    let ronin = s.find_on_battlefield(P0, &REINFORCED_RONIN).unwrap();
    assert!(s.has_keyword(ronin, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &REINFORCED_RONIN).is_none());
    assert!(s.find_in_hand(P0, &REINFORCED_RONIN).is_some());
}

/// Reinforced Ronin: channel from hand draws a card.
#[test]
fn reinforced_ronin_channel_draws() {
    let s = Scenario::new()
        .hand(P0, &[REINFORCED_RONIN])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ronin = s.find_in_hand(P0, &REINFORCED_RONIN).unwrap();
    let i = ability_index(&s, ronin, "Channel");
    let s = resolve_top(&activate(&s, P0, ronin, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &REINFORCED_RONIN).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Scrap Welder: {T}, sacrifice an artifact with mana value X: return an
/// artifact card with mana value less than X; it gains haste until end of
/// turn.
#[test]
fn scrap_welder_returns_a_cheaper_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAP_WELDER])
        .permanent(P0, rock_costing(3))
        .card_in_graveyard(P0, rock_costing(2))
        .card_in_graveyard(P0, rock_costing(3))
        .build();
    let welder = s.find_on_battlefield(P0, &SCRAP_WELDER).unwrap();
    let three = s.find_on_battlefield(P0, &rock_costing_id(3)).unwrap();
    let two = s.find_in_graveyard(P0, &rock_costing_id(2)).unwrap();
    let also_three = s.find_in_graveyard(P0, &rock_costing_id(3)).unwrap();
    let i = ability_index(&s, welder, "Sacrifice an artifact");
    let sacrificing = Payment {
        additional: vec![AdditionalCost::Sacrifice(three)],
        ..Payment::from_pool()
    };
    // Equal mana value isn't less than X.
    assert!(
        activate_x(
            &s,
            P0,
            welder,
            i,
            vec![Target::Object(also_three)],
            sacrificing.clone(),
            3
        )
        .is_err()
    );
    let s = resolve_top(
        &activate_x(&s, P0, welder, i, vec![Target::Object(two)], sacrificing, 3).unwrap(),
    );
    let back = s.find_on_battlefield(P0, &rock_costing_id(2)).unwrap();
    assert!(s.has_keyword(back, Keyword::Haste));
    assert!(s.object(welder).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &rock_costing_id(3)).is_some());
}

/// Scrapyard Steelbreaker: {1}, sacrifice another artifact: +2/+1 until end
/// of turn; it can't sacrifice itself.
#[test]
fn scrapyard_steelbreaker_sacrifices_another_artifact_for_a_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPYARD_STEELBREAKER])
        .permanent(P0, test_rock())
        .mana(P0, ManaType::Red, 1)
        .build();
    let breaker = s.find_on_battlefield(P0, &SCRAPYARD_STEELBREAKER).unwrap();
    let rock = s.find_on_battlefield(P0, &test_rock_id()).unwrap();
    let i = ability_index(&s, breaker, "Sacrifice another artifact");
    assert!(
        activate(
            &s,
            P0,
            breaker,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(breaker)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            breaker,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(rock)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(breaker), s.toughness(breaker)), (Some(5), Some(5)));
    assert!(s.find_in_graveyard(P0, &test_rock_id()).is_some());
}

/// Towashi Songshaper: another artifact you control entering gives +1/+0
/// until end of turn; an opponent's doesn't.
#[test]
fn towashi_songshaper_grows_when_another_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWASHI_SONGSHAPER])
        .card_in_hand(P0, test_rock())
        .build();
    let towashi = s.find_on_battlefield(P0, &TOWASHI_SONGSHAPER).unwrap();
    assert_eq!(s.power(towashi), Some(2));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &test_rock_id(),
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(towashi), Some(3));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOWASHI_SONGSHAPER])
        .card_in_hand(P1, test_rock())
        .build();
    let towashi = theirs.find_on_battlefield(P0, &TOWASHI_SONGSHAPER).unwrap();
    let theirs = settle(&resolve_top(&cast(
        &theirs,
        P1,
        &test_rock_id(),
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(theirs.power(towashi), Some(2));
}

/// Towashi Songshaper: it doesn't count itself entering.
#[test]
fn towashi_songshaper_ignores_its_own_entering() {
    let s = Scenario::new()
        .hand(P0, &[TOWASHI_SONGSHAPER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &TOWASHI_SONGSHAPER,
        vec![],
        Payment::from_pool(),
    )));
    let towashi = s.find_on_battlefield(P0, &TOWASHI_SONGSHAPER).unwrap();
    assert_eq!(s.power(towashi), Some(2));
}

/// Twinshot Sniper: reach; 2 damage to any target when it enters.
#[test]
fn twinshot_sniper_shoots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TWINSHOT_SNIPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWINSHOT_SNIPER,
        vec![],
        Payment::from_pool(),
    ));
    let sniper = s.find_on_battlefield(P0, &TWINSHOT_SNIPER).unwrap();
    assert!(s.has_keyword(sniper, Keyword::Reach));
    let face = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(face.player(P1).life, 18);
    let creature = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(creature.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Twinshot Sniper: channel deals 2 damage to any target from the hand.
#[test]
fn twinshot_sniper_channel_deals_two_damage() {
    let s = Scenario::new()
        .hand(P0, &[TWINSHOT_SNIPER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let sniper = s.find_in_hand(P0, &TWINSHOT_SNIPER).unwrap();
    let i = ability_index(&s, sniper, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sniper,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &TWINSHOT_SNIPER).is_some());
}

/// Unstoppable Ogre: when it enters, target creature can't block this turn.
#[test]
fn unstoppable_ogre_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .hand(P0, &[UNSTOPPABLE_OGRE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSTOPPABLE_OGRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(grizzly)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: grizzly,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "it can't block");
    let _ = block(&s, P1, elves, bear);
}

/// Upriser Renegade: +2/+0 for each other modified creature you control.
#[test]
fn upriser_renegade_counts_other_modified_creatures() {
    let plain = Scenario::new()
        .battlefield(P0, &[UPRISER_RENEGADE, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let renegade = plain.find_on_battlefield(P0, &UPRISER_RENEGADE).unwrap();
    assert_eq!(plain.power(renegade), Some(1));
    let s = with_counter(
        with_counter(
            Scenario::new().battlefield(P0, &[UPRISER_RENEGADE, BEAR_CUB, GRIZZLY_BEARS]),
            P0,
            &BEAR_CUB,
        ),
        P0,
        &GRIZZLY_BEARS,
    )
    .battlefield(P1, &[LLANOWAR_ELVES])
    .build();
    let renegade = s.find_on_battlefield(P0, &UPRISER_RENEGADE).unwrap();
    assert_eq!(s.power(renegade), Some(5));
    // Its own counter doesn't count.
    let s = with_counter(
        Scenario::new().battlefield(P0, &[UPRISER_RENEGADE]),
        P0,
        &UPRISER_RENEGADE,
    )
    .build();
    let renegade = s.find_on_battlefield(P0, &UPRISER_RENEGADE).unwrap();
    assert_eq!(s.power(renegade), Some(2));
}

/// Thundering Raiju: haste; attacking puts a +1/+1 counter on a creature
/// you control, then deals damage to each opponent equal to the other
/// modified creatures you control.
#[test]
fn thundering_raiju_counts_modified_creatures_after_the_counter() {
    let build = || {
        with_counter(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[THUNDERING_RAIJU, BEAR_CUB, GRIZZLY_BEARS]),
            P0,
            &GRIZZLY_BEARS,
        )
        .build()
    };
    let s = build();
    let raiju = s.find_on_battlefield(P0, &THUNDERING_RAIJU).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(raiju, Keyword::Haste));
    // The counter on another creature makes it modified: 2 damage.
    let s1 = attack(&s, P0, &[raiju], P1);
    let s1 = resolve_top(&choose_targets(&s1, P0, vec![Target::Object(bear)]));
    assert_eq!(s1.player(P1).life, 18);
    // The counter on Raiju itself doesn't count: 1 damage.
    let s2 = attack(&s, P0, &[raiju], P1);
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![Target::Object(raiju)]));
    assert_eq!(s2.player(P1).life, 19);
    assert_eq!(s2.power(raiju), Some(4));
}

/// Tempered in Solitude: when a creature you control attacks alone, exile
/// the top card of your library and play it this turn.
#[test]
fn tempered_in_solitude_exiles_the_top_card_when_attacking_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEMPERED_IN_SOLITUDE, BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let alone = resolve_top(&attack(&s, P0, &[bear], P1));
    let mountain = exiled(&alone, &MOUNTAIN);
    assert_eq!(alone.player(P0).library.len(), 1);
    // Land plays are main-phase only; advance to the second main phase.
    let main = advance_until(&alone, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let played = act(&main, GameAction::play_land(P0, mountain).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let together = attack(&s, P0, &[bear, grizzly], P1);
    assert!(together.stack.is_empty());
    assert!(together.exile.is_empty());
}

// ----- Sagas -------------------------------------------------------------------

/// Advances from P0's draw step: the lore counter is added as the precombat
/// main begins and the chapter ability goes on the stack (or asks for targets).
fn to_chapter(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

/// Fable of the Mirror-Breaker, chapter I: a 2/2 red Goblin Shaman token
/// that makes a Treasure when it attacks.
#[test]
fn fable_of_the_mirror_breaker_chapter_one_makes_a_goblin_shaman() {
    let s = Scenario::new()
        .hand(P0, &[FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI,
        vec![],
        Payment::from_pool(),
    )));
    let shamans = named_permanents(&s, P0, "Goblin Shaman Token");
    assert_eq!(shamans.len(), 1);
    assert_eq!(
        (s.power(shamans[0]), s.toughness(shamans[0])),
        (Some(2), Some(2))
    );
}

/// Fable of the Mirror-Breaker, chapter II: discard up to two cards, then
/// draw that many.
#[test]
fn fable_of_the_mirror_breaker_chapter_two_loots_up_to_two() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI])
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[MOUNTAIN, SWAMP, PLAINS])
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let asked = resolve_top(&to_chapter(&s));
    assert!(matches!(asked.pending, Some(Decision::EffectChoice { .. })));
    let two = choose(&asked, P0, vec![forest, island]);
    assert_eq!(two.player(P0).hand.len(), 2);
    assert!(two.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(two.find_in_graveyard(P0, &FOREST).is_some());
    let one = choose(&asked, P0, vec![forest]);
    assert_eq!(one.player(P0).hand.len(), 2);
    assert!(one.find_in_hand(P0, &ISLAND).is_some());
    assert!(one.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(one.find_in_hand(P0, &SWAMP).is_none());
    let none = choose(&asked, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 2);
    assert!(none.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Fable of the Mirror-Breaker, chapter III: it returns transformed as
/// Reflection of Kiki-Jiki.
#[test]
fn fable_of_the_mirror_breaker_transforms_into_reflection_of_kiki_jiki() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI])
        .counters(
            P0,
            &FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, SWAMP])
        .build();
    let s = settle(&to_chapter(&s));
    let fable = s
        .find_on_battlefield(P0, &FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI)
        .unwrap();
    assert_eq!(face_name(&s, fable), "Reflection of Kiki-Jiki");
    assert_eq!((s.power(fable), s.toughness(fable)), (Some(2), Some(2)));
}

/// Reflection of Kiki-Jiki: {1}, {T}: a hasty token copy of another
/// nonlegendary creature you control, sacrificed at the next end step.
#[test]
fn reflection_of_kiki_jiki_copies_a_nonlegendary_creature() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI])
        .battlefield(P0, &[GRIZZLY_BEARS, ATSUSHI_THE_BLAZING_SKY])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let reflection = s
        .find_on_battlefield(P0, &FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI)
        .unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let atsushi = s.find_on_battlefield(P0, &ATSUSHI_THE_BLAZING_SKY).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, reflection, "copy of another");
    // Legendary, an opponent's, or itself: illegal.
    for bad in [atsushi, theirs, reflection] {
        assert!(
            activate(
                &s,
                P0,
                reflection,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            reflection,
            i,
            vec![Target::Object(grizzly)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears" && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    assert!(s.has_keyword(copies[0], Keyword::Haste));
    let s = through_end_step(&s);
    assert!(
        s.permanents()
            .all(|o| !(o.card.name == "Grizzly Bears" && o.card.is_token)),
        "sacrificed at the end step"
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Reflection of Kiki-Jiki (rule 701.21a): the token's delayed sacrifice is
/// its activator's; given away before the end step, it stays.
#[test]
fn reflection_of_kiki_jiki_token_given_away_isnt_sacrificed() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let reflection = s
        .find_on_battlefield(P0, &FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI)
        .unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, reflection, "copy of another");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            reflection,
            i,
            vec![Target::Object(grizzly)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let token = s
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears" && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    let s = give_away(&s, P0, token);
    let s = through_end_step(&s);
    assert_eq!(
        s.object(token).map(|o| o.controller),
        Some(P1),
        "not sacrificed"
    );
}

/// Kumano Faces Kakkazan, chapter I: 1 damage to each opponent and each
/// planeswalker they control.
#[test]
fn kumano_faces_kakkazan_chapter_one_pings_opponents_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO])
        .permanent(P1, test_jace())
        .permanent(P0, test_jace())
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    let theirs = s
        .find_on_battlefield(P1, &OracleId::new("test-jace"))
        .unwrap();
    let mine = s
        .find_on_battlefield(P0, &OracleId::new("test-jace"))
        .unwrap();
    assert_eq!(s.object(theirs).unwrap().counter(&CounterKind::Loyalty), 2);
    assert_eq!(s.object(mine).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Kumano Faces Kakkazan, chapter II: the next creature spell you cast this
/// turn enters with an additional +1/+1 counter; only that one.
#[test]
fn kumano_faces_kakkazan_chapter_two_adds_a_counter_to_the_next_creature() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[
                KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let s = settle(&to_chapter(&s));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&lands[..2]),
    )));
    let first = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(first), Some(3), "a 2/2 with an additional counter");
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&lands[2..]),
    )));
    let both = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(both.len(), 2);
    let powers: Vec<Option<i32>> = both.iter().map(|b| s.power(*b)).collect();
    assert!(
        powers.contains(&Some(2)) && powers.contains(&Some(3)),
        "{powers:?}"
    );
}

/// Kumano Faces Kakkazan, chapter III: it returns as Etching of Kumano, a
/// 2/2 with haste.
#[test]
fn kumano_faces_kakkazan_becomes_etching_of_kumano() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO])
        .counters(
            P0,
            &KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO,
            CounterKind::lore(),
            1,
        )
        .build();
    let s = settle(&to_chapter(&s));
    let etching = s
        .find_on_battlefield(P0, &KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO)
        .unwrap();
    assert_eq!(face_name(&s, etching), "Etching of Kumano");
    assert_eq!((s.power(etching), s.toughness(etching)), (Some(2), Some(2)));
    assert!(s.has_keyword(etching, Keyword::Haste));
}

/// Etching of Kumano: a creature dealt damage this turn by a source you
/// controlled is exiled instead of dying; one that an opponent's source
/// killed isn't.
#[test]
fn etching_of_kumano_exiles_creatures_your_sources_damaged() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1, "exiled instead");
    // An opponent's source killing your creature: it dies as usual.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// The Shattered States Era, chapter I: gain control of target creature
/// until end of turn, untap it, it gains haste.
#[test]
fn the_shattered_states_era_chapter_one_steals_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let asked = resolve_top(&cast(
        &s,
        P0,
        &THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        asked.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let s = resolve_top(&choose_targets(&asked, P0, vec![Target::Object(bears)]));
    let bears = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("now yours");
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// The Shattered States Era, chapter II: your creatures get +1/+0 until end
/// of turn (not the opponent's).
#[test]
fn the_shattered_states_era_chapter_two_pumps_your_creatures() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let (p, _) = bear_cub_pt();
    let s = settle(&to_chapter(&s));
    assert_eq!(s.power(bear), Some(p + 1));
    assert_eq!(s.power(theirs), Some(2));
}

/// The Shattered States Era, chapter III: Nameless Conqueror, a 3/3 with
/// trample and haste.
#[test]
fn the_shattered_states_era_becomes_nameless_conqueror() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR])
        .counters(
            P0,
            &THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR,
            CounterKind::lore(),
            1,
        )
        .build();
    let s = settle(&to_chapter(&s));
    let conqueror = s
        .find_on_battlefield(P0, &THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR)
        .unwrap();
    assert_eq!(face_name(&s, conqueror), "Nameless Conqueror");
    assert_eq!(
        (s.power(conqueror), s.toughness(conqueror)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(conqueror, Keyword::Trample));
    assert!(s.has_keyword(conqueror, Keyword::Haste));
}

/// Explosive Entry: an artifact creature may be chosen for both targets
/// (two instances of the word "target", rule 115.3).
#[test]
fn explosive_entry_may_target_an_artifact_creature_twice() {
    let s = Scenario::new()
        .battlefield(P1, &[UNSTOPPABLE_OGRE])
        .hand(P0, &[EXPLOSIVE_ENTRY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ogre = s.find_on_battlefield(P1, &UNSTOPPABLE_OGRE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_ENTRY,
        vec![Target::Object(ogre), Target::Object(ogre)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &UNSTOPPABLE_OGRE).is_none());
}

// ----- Sokenzan Smelter ---------------------------------------------------------

fn sokenzan_smelter_at_combat(mine: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SOKENZAN_SMELTER, MOUNTAIN])
        .battlefield(P0, mine)
        .build();
    resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    }))
}

/// Sokenzan Smelter: at the beginning of combat, pay {1} and sacrifice an
/// artifact to create a 3/1 red Construct with haste.
#[test]
fn sokenzan_smelter_pays_and_sacrifices_for_a_construct() {
    let s = sokenzan_smelter_at_combat(&[ORNITHOPTER]);
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Sacrifice(thopter)],
            ..Payment::tap(&[mountain])
        }),
    );
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    let construct = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Construct Token")
        .expect("a Construct token");
    assert_eq!(
        (s.power(construct), s.toughness(construct)),
        (Some(3), Some(1))
    );
    assert!(s.has_keyword(construct, Keyword::Haste));
}

/// Sokenzan Smelter: without an artifact, nothing is asked and nothing is
/// made; declining makes nothing either.
#[test]
fn sokenzan_smelter_needs_an_artifact() {
    let s = sokenzan_smelter_at_combat(&[]);
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 2);
    let s = sokenzan_smelter_at_combat(&[ORNITHOPTER]);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert_eq!(s.battlefield.len(), 3);
}
