//! Behaviour tests for the black Guildpact (GPT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bolt(s: &GameState, what: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(what)],
        Payment::from_pool(),
    ))
}

fn discard_one(s: &GameState, p: PlayerId) -> GameState {
    if s.pending.is_some() {
        let first = s.player(p).hand[0];
        choose(s, p, vec![first])
    } else {
        s.clone()
    }
}

/// Cry of Contrition: target player discards; after resolving it haunts a
/// creature; when that creature dies, target player discards again.
#[test]
fn cry_of_contrition_discards_now_and_when_the_haunted_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[CRY_OF_CONTRITION, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRY_OF_CONTRITION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = discard_one(&s, P1);
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.player(P0).graveyard.is_empty(), "exiled haunting");
    let s = bolt(&s, bears);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = discard_one(&s, P1);
    assert!(s.player(P1).hand.is_empty());
}

/// Seize the Soul: destroys a nonwhite, nonblack creature and makes a 1/1
/// flying Spirit; when the creature it haunts dies, it does it again.
/// Ruling: with an illegal target, no token.
#[test]
fn seize_the_soul_haunts() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_THE_SOUL, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, RAGING_GOBLIN])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let goblin = s.find_on_battlefield(P1, &RAGING_GOBLIN).unwrap();
    // White Lions can't be its target.
    assert!(
        try_cast(
            &s,
            P0,
            &SEIZE_THE_SOUL,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEIZE_THE_SOUL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let spirits = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Spirit Token")
            .count()
    };
    assert_eq!(spirits(&s), 1);
    // It haunts the Lions.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    let s = bolt(&s, lions);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(s.object(goblin).is_none());
    assert_eq!(spirits(&s), 2);
}

/// Necromancer's Magemark: "Creatures you control that are enchanted get
/// +1/+1. If a creature you control that's enchanted would die, return it
/// to its owner's hand instead." Ruling: only the creature returns; its
/// Auras go to the graveyard.
#[test]
fn necromancers_magemark_returns_a_dying_enchanted_creature_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &NECROMANCERS_MAGEMARK, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(bears), Some(3), "enchanted: +1/+1");
    assert_eq!(s.power(giant), Some(3), "not enchanted");
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &NECROMANCERS_MAGEMARK).is_some());
}

/// Necromancer's Magemark: a creature you control without an Aura dies as
/// usual.
#[test]
fn necromancers_magemark_leaves_unenchanted_creatures_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &NECROMANCERS_MAGEMARK, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

fn tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.controller == p
        })
        .collect()
}

/// Abyssal Nocturnus: "Whenever an opponent discards a card, this creature
/// gets +2/+2 and gains fear until end of turn." Lore Broker makes each
/// player discard: only the opponent's discard triggers it.
#[test]
fn abyssal_nocturnus_grows_when_the_opponent_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_NOCTURNUS, LORE_BROKER])
        .hand(P0, &[SHOCK])
        .hand(P1, &[PLAINS])
        .library(P0, &[FOREST])
        .library(P1, &[MOUNTAIN])
        .build();
    let nocturnus = bf(&s, P0, &ABYSSAL_NOCTURNUS);
    let broker = bf(&s, P0, &LORE_BROKER);
    let i = ability_index(&s, broker, "Each player draws");
    let s = resolve_top(&activate(&s, P0, broker, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0]]);
    let s = settle(&s);
    assert_eq!(
        (s.power(nocturnus), s.toughness(nocturnus)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(nocturnus, Keyword::Fear));
}

/// Caustic Rain: "Exile target land."
#[test]
fn caustic_rain_exiles_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[CAUSTIC_RAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &CAUSTIC_RAIN,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAUSTIC_RAIN,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Cryptwailing: "{1}, Exile two creature cards from your graveyard: Target
/// player discards a card. Activate only as a sorcery."
#[test]
fn cryptwailing_exiles_two_creature_cards_to_make_them_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTWAILING])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .hand(P1, &[PLAINS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = bf(&s, P0, &CRYPTWAILING);
    let i = ability_index(&s, c, "Exile two creature cards");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Exile(bears), AdditionalCost::Exile(shock)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "an instant isn't a creature card"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Exile(bears), AdditionalCost::Exile(giant)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_in_graveyard(P1, &PLAINS).is_some(), "discarded");
}

/// Daggerclaw Imp: "Flying. This creature can't block."
#[test]
fn daggerclaw_imp_cannot_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAGGERCLAW_IMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let imp = bf(&s, P0, &DAGGERCLAW_IMP);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(imp, Keyword::Flying));
    let s = attack(&s, P1, &[angel], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(imp, angel)]).is_err());
}

/// Exhumer Thrull: "When this creature enters or the creature it haunts
/// dies, return target creature card from your graveyard to your hand."
#[test]
fn exhumer_thrull_returns_a_creature_card_when_it_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[EXHUMER_THRULL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &EXHUMER_THRULL, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Hissing Miasma: "Whenever a creature attacks you, its controller loses 1
/// life."
#[test]
fn hissing_miasma_drains_the_attackers_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HISSING_MIASMA])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "once for each attacker");
}

/// Orzhov Euthanist: "When this creature enters or the creature it haunts
/// dies, destroy target creature that was dealt damage this turn."
#[test]
fn orzhov_euthanist_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[ORZHOV_EUTHANIST, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORZHOV_EUTHANIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Giant wasn't dealt damage"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Ostiary Thrull: "{W}, {T}: Tap target creature."
#[test]
fn ostiary_thrull_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OSTIARY_THRULL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let thrull = bf(&s, P0, &OSTIARY_THRULL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, thrull, "Tap target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            thrull,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Plagued Rusalka: "{B}, Sacrifice a creature: Target creature gets -1/-1
/// until end of turn."
#[test]
fn plagued_rusalka_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUED_RUSALKA, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let rusalka = bf(&s, P0, &PLAGUED_RUSALKA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, rusalka, "-1/-1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rusalka,
            i,
            vec![Target::Object(lions)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "2/1 became 1/0"
    );
}

/// Poisonbelly Ogre: "Whenever another creature enters, its controller
/// loses 1 life." Whoever controls the creature, not the Ogre's controller.
#[test]
fn poisonbelly_ogre_drains_the_entering_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[POISONBELLY_OGRE])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POISONBELLY_OGRE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20, "the Ogre's controller loses nothing");
}

/// Restless Bones: "{3}{B}, {T}: Target creature gains swampwalk until end
/// of turn. {1}{B}: Regenerate this creature."
#[test]
fn restless_bones_grants_swampwalk_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_BONES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bones = bf(&s, P0, &RESTLESS_BONES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bones, "swampwalk");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bones,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Swampwalk));

    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_BONES])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bones = bf(&s, P0, &RESTLESS_BONES);
    let i = ability_index(&s, bones, "Regenerate");
    let s = resolve_top(&activate(&s, P0, bones, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bones)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &RESTLESS_BONES).is_some());
}

/// Revenant Patriarch: "When this creature enters, if {W} was spent to cast
/// it, target player skips their next combat phase. This creature can't
/// block."
#[test]
fn revenant_patriarch_skips_combat_only_with_white_mana() {
    let s = Scenario::new()
        .hand(P0, &[REVENANT_PATRIARCH])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVENANT_PATRIARCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    // The next combat phase of P0 is skipped: the end step comes first.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat || s.turn.step == Step::End
    });
    assert_eq!(s.turn.step, Step::End);

    let s = Scenario::new()
        .hand(P0, &[REVENANT_PATRIARCH])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &REVENANT_PATRIARCH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none(), "no trigger without white mana");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat || s.turn.step == Step::End
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
}

/// Revenant Patriarch can't block.
#[test]
fn revenant_patriarch_cannot_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REVENANT_PATRIARCH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let patriarch = bf(&s, P0, &REVENANT_PATRIARCH);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(patriarch, giant)]).is_err());
}

/// Sanguine Praetor: "{B}, Sacrifice a creature: Destroy each creature with
/// the same mana value as the sacrificed creature."
#[test]
fn sanguine_praetor_destroys_creatures_with_the_sacrificed_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINE_PRAETOR, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let praetor = bf(&s, P0, &SANGUINE_PRAETOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, praetor, "Destroy each creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            praetor,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(
        s.find_on_battlefield(P0, &SANGUINE_PRAETOR).is_some(),
        "mana value 8"
    );
}

/// Skeletal Vampire: "Flying. When this creature enters, create two 1/1 black
/// Bat creature tokens with flying. {3}{B}{B}, Sacrifice a Bat: Create two
/// ... Sacrifice a Bat: Regenerate this creature."
#[test]
fn skeletal_vampire_makes_bats_and_uses_them() {
    let s = Scenario::new()
        .hand(P0, &[SKELETAL_VAMPIRE])
        .mana(P0, ManaType::Black, 11)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SKELETAL_VAMPIRE,
        vec![],
        Payment::from_pool(),
    )));
    let bats = tokens(&s, P0);
    assert_eq!(bats.len(), 2);
    let vampire = bf(&s, P0, &SKELETAL_VAMPIRE);
    assert!(s.has_keyword(vampire, Keyword::Flying));
    let i = ability_index(&s, vampire, "Regenerate");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vampire,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bats[0])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens(&s, P0).len(), 1);

    let bat = tokens(&s, P0)[0];
    let i = ability_index(&s, vampire, "Create two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vampire,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bat)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens(&s, P0).len(), 2);
}

/// Smogsteed Rider: "Whenever this creature attacks, each other attacking
/// creature gains fear until end of turn." Not itself.
#[test]
fn smogsteed_rider_gives_fear_to_the_other_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SMOGSTEED_RIDER, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let rider = bf(&s, P0, &SMOGSTEED_RIDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[rider, bears], P1);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Fear));
    assert!(!s.has_keyword(rider, Keyword::Fear));
    assert!(!s.has_keyword(giant, Keyword::Fear), "not attacking");
}
