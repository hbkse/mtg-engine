//! Behaviour tests for the white Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Kindly Ancestor // Ancestor's Embrace: "Disturb {1}{W}" (rule
/// 702.146a): cast transformed, it's an Aura targeting a creature (712.8a:
/// its back face says what it targets); the enchanted creature has
/// lifelink.
#[test]
fn kindly_ancestor_returns_as_ancestors_embrace() {
    let s = Scenario::new()
        .graveyard(P0, &[KINDLY_ANCESTOR_ANCESTORS_EMBRACE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_graveyard(P0, &KINDLY_ANCESTOR_ANCESTORS_EMBRACE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // The target query judges the back face (an Aura's enchant target).
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::spell(card).transformed(true))
            .unwrap();
    assert_eq!(options.len(), 1, "the Aura's one target");
    let offer = queries::playable_cards(&s, P0)
        .cards
        .into_iter()
        .find(|c| c.object == card)
        .unwrap();
    assert!(offer.transformed);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment {
            alternative: Some(AlternativeCost::Disturb),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let aura = s
        .find_on_battlefield(P0, &KINDLY_ANCESTOR_ANCESTORS_EMBRACE)
        .unwrap();
    assert_eq!(face_name(&s, aura), "Ancestor's Embrace");
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

fn kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Radiant Grace: "Enchanted creature gets +1/+0 and has vigilance." and
/// "When enchanted creature dies, return this card to the battlefield
/// transformed under your control attached to target opponent." Radiant
/// Restraints: "Creatures enchanted player controls enter tapped."
#[test]
fn radiant_grace_returns_as_radiant_restraints_on_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RADIANT_GRACE_RADIANT_RESTRAINTS])
        .card_in_hand(P0, kill())
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RADIANT_GRACE_RADIANT_RESTRAINTS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let restraints = s
        .find_on_battlefield(P0, &RADIANT_GRACE_RADIANT_RESTRAINTS)
        .unwrap();
    assert_eq!(face_name(&s, restraints), "Radiant Restraints");
    assert_eq!(s.object(restraints).unwrap().attached_to_player, Some(P1));
}

// ----- Angelic Quartermaster to Welcoming Vampire -----

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_of(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn finish(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn disturb() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    }
}

// ----- Angelic Quartermaster -------------------------------------------------------------

#[test]
fn angelic_quartermaster_puts_counters_on_up_to_two_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ANGELIC_QUARTERMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_QUARTERMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &ANGELIC_QUARTERMASTER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "other creatures only"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = finish(s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, cub), 1);
    assert!(s.has_keyword(angel, Keyword::Flying));
}

// ----- Arm the Cathars -------------------------------------------------------------------

#[test]
fn arm_the_cathars_pumps_three_different_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ARM_THE_CATHARS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SPINED_KAROK])
        .mana(P0, ManaType::White, 3)
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    // The same creature can't be the first and second target.
    assert!(
        try_cast(
            &s,
            P0,
            &ARM_THE_CATHARS,
            vec![Target::Object(a), Target::Object(a)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARM_THE_CATHARS,
        vec![Target::Object(a), Target::Object(b), Target::Object(c)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, a), (Some(5), Some(5)));
    assert_eq!(pt(&s, b), (Some(4), Some(4)));
    assert_eq!(pt(&s, c), (Some(3), Some(5)));
    assert!(s.has_keyword(a, Keyword::Vigilance) && s.has_keyword(c, Keyword::Vigilance));
    // Up to one: a single target is fine.
    let s = Scenario::new()
        .hand(P0, &[ARM_THE_CATHARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARM_THE_CATHARS,
        vec![Target::Object(a)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, a), (Some(5), Some(5)));
}

// ----- Bride's Gown ----------------------------------------------------------------------

#[test]
fn brides_gown_gives_plus_two_power() {
    let s = Scenario::new()
        .hand(P0, &[BRIDES_GOWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BRIDES_GOWN, vec![], Payment::from_pool()));
    let gown = s.find_on_battlefield(P0, &BRIDES_GOWN).unwrap();
    let i = ability_index(&s, gown, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gown,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(4), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

// ----- By Invitation Only ----------------------------------------------------------------

#[test]
fn by_invitation_only_makes_each_player_sacrifice_the_chosen_number() {
    let s = Scenario::new()
        .hand(P0, &[BY_INVITATION_ONLY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SPINED_KAROK])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BY_INVITATION_ONLY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Each player picks one creature to sacrifice.
    let mut s = s;
    while s.pending.is_some() {
        let (p, c) = match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Sacrifice { candidates, .. },
                ..
            }) => (*player, candidates[0]),
            other => panic!("{other:?}"),
        };
        s = choose(&s, p, vec![c]);
    }
    assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 1);
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 1);
}

// ----- Cemetery Protector ----------------------------------------------------------------

#[test]
fn cemetery_protector_makes_humans_for_matching_spells_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_PROTECTOR, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT, MOUNTAIN])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEMETERY_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = finish(s);
    let s = choose(&s, P0, vec![mountain]);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Mountain")
    );
    // A creature spell shares no type with a land card.
    let s = finish(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count_of(&s, P0, "Human Token"), 0);
    // Playing a land does.
    let s = finish(play_land(&s, P0, &FOREST));
    assert_eq!(count_of(&s, P0, "Human Token"), 1);
}

// ----- Circle of Confinement -------------------------------------------------------------

#[test]
fn circle_of_confinement_exiles_a_cheap_creature_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[CIRCLE_OF_CONFINEMENT, SANCTIFY])
        .battlefield(P1, &[UNHOLY_OFFICIANT, HILL_GIANT])
        .hand(P1, &[UNHOLY_OFFICIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::White, 4)
        .build();
    let vampire = s.find_on_battlefield(P1, &UNHOLY_OFFICIANT).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CIRCLE_OF_CONFINEMENT,
        vec![],
        Payment::from_pool(),
    ));
    // Mana value 4 is too much.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(vampire)]);
    let s = finish(s);
    assert!(s.find_on_battlefield(P1, &UNHOLY_OFFICIANT).is_none());
    // The opponent casting another one of that Vampire on their turn gains
    // us 2 life.
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::PrecombatMain
    });
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::White, 1);
    let s = finish(cast(
        &s,
        P1,
        &UNHOLY_OFFICIANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::PrecombatMain
    });
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::White, 2);
    // Destroying the Circle returns the creature.
    let circle = s.find_on_battlefield(P0, &CIRCLE_OF_CONFINEMENT).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(circle)],
        Payment::from_pool(),
    ));
    assert_eq!(count_of(&s, P1, "Unholy Officiant"), 2);
}

// ----- Dawnhart Geist --------------------------------------------------------------------

#[test]
fn dawnhart_geist_gains_life_for_enchantment_spells() {
    let s = Scenario::new()
        .hand(P0, &[PACIFISM, GRIZZLY_BEARS])
        .battlefield(P0, &[DAWNHART_GEIST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = finish(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    let s = finish(cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Estwald Shieldbasher --------------------------------------------------------------

#[test]
fn estwald_shieldbasher_may_pay_one_for_indestructible() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ESTWALD_SHIELDBASHER])
            .mana(P0, ManaType::White, 1)
            .build();
        let basher = s.find_on_battlefield(P0, &ESTWALD_SHIELDBASHER).unwrap();
        let s = attack(&s, P0, &[basher], P1);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        assert_eq!(s.has_keyword(basher, Keyword::Indestructible), pay_it);
    }
}

// ----- Fleeting Spirit -------------------------------------------------------------------

#[test]
fn fleeting_spirit_gets_first_strike_and_can_blink_away() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETING_SPIRIT])
        .graveyard(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let spirit = s.find_on_battlefield(P0, &FLEETING_SPIRIT).unwrap();
    let i = ability_index(&s, spirit, "first strike");
    let three: Vec<ObjectId> = s.player(P0).graveyard[..3].to_vec();
    let first = resolve_top(
        &activate(
            &s,
            P0,
            spirit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(three[0])]
                    .into_iter()
                    .chain(three[1..].iter().map(|id| AdditionalCost::Exile(*id)))
                    .collect(),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(first.has_keyword(spirit, Keyword::FirstStrike));
    assert_eq!(first.player(P0).graveyard.len(), 1);
    // Discard to blink: gone now, back at the beginning of the next end step.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let j = ability_index(&s, spirit, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spirit,
            j,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &FLEETING_SPIRIT).is_none());
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = finish(s);
    assert!(s.find_on_battlefield(P0, &FLEETING_SPIRIT).is_some());
}

// ----- Hallowed Haunting -----------------------------------------------------------------

#[test]
fn hallowed_haunting_grants_flying_with_seven_enchantments_and_makes_spirit_clerics() {
    let s = Scenario::new()
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[HALLOWED_HAUNTING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = finish(cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let cleric = s
        .find_on_battlefield_named(P0, "Spirit Cleric Token")
        .unwrap();
    assert_eq!(pt(&s, cleric), (Some(1), Some(1)), "it is the only Spirit");

    let seven = [
        HALLOWED_HAUNTING,
        SIGARDAS_SUMMONS,
        SIGARDAS_SUMMONS,
        SIGARDAS_SUMMONS,
        SIGARDAS_SUMMONS,
        SIGARDAS_SUMMONS,
        SIGARDAS_SUMMONS,
    ];
    let s = Scenario::new()
        .battlefield(P0, &seven)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying) && s.has_keyword(bears, Keyword::Vigilance));
}

// ----- Heron of Hope and Heron-Blessed Geist ---------------------------------------------

#[test]
fn heron_of_hope_adds_one_to_life_gained_and_can_gain_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[SANCTIFY])
        .battlefield(P0, &[HERON_OF_HOPE])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 4)
        .build();
    let heron = s.find_on_battlefield(P0, &HERON_OF_HOPE).unwrap();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(orni)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24, "3 life plus 1");
    let i = ability_index(&s, heron, "lifelink");
    let s = resolve_top(&activate(&s, P0, heron, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(heron, Keyword::Lifelink));
}

#[test]
fn heron_blessed_geist_makes_spirits_from_the_graveyard_with_an_enchantment() {
    let build = |enchantment: bool| {
        let mut sc =
            Scenario::new()
                .graveyard(P0, &[HERON_BLESSED_GEIST])
                .mana(P0, ManaType::White, 4);
        if enchantment {
            sc = sc.battlefield(P0, &[SIGARDAS_SUMMONS]);
        }
        sc.build()
    };
    let s = build(false);
    let geist = s.find_in_graveyard(P0, &HERON_BLESSED_GEIST).unwrap();
    assert!(activate(&s, P0, geist, 0, vec![], Payment::from_pool()).is_err());
    let s = build(true);
    let geist = s.find_in_graveyard(P0, &HERON_BLESSED_GEIST).unwrap();
    let i = ability_index(&s, geist, "Create two");
    let s = resolve_top(&activate(&s, P0, geist, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_of(&s, P0, "Spirit Token"), 2);
    assert!(s.find_in_graveyard(P0, &HERON_BLESSED_GEIST).is_none());
}

// ----- Militia Rallier and Nebelgast Beguiler --------------------------------------------

#[test]
fn militia_rallier_can_t_attack_alone_and_untaps_a_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MILITIA_RALLIER, GRIZZLY_BEARS])
        .build();
    let rallier = s.find_on_battlefield(P0, &MILITIA_RALLIER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: rallier,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[rallier, bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = finish(s);
    assert!(!s.object(bears).unwrap().tapped, "untapped by the trigger");
    assert!(s.object(rallier).unwrap().tapped);
}

#[test]
fn nebelgast_beguiler_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NEBELGAST_BEGUILER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let beguiler = s.find_on_battlefield(P0, &NEBELGAST_BEGUILER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, beguiler, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            beguiler,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Nurturing Presence ----------------------------------------------------------------

#[test]
fn nurturing_presence_makes_a_spirit_and_pumps_the_enchanted_creature_on_each_entry() {
    let s = Scenario::new()
        .hand(P0, &[NURTURING_PRESENCE, BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NURTURING_PRESENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = finish(s);
    assert_eq!(count_of(&s, P0, "Spirit Token"), 1);
    // Another creature entering pumps it.
    let before = pt(&s, bears);
    let s = finish(cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, bears).0, before.0.map(|p| p + 1));
}

// ----- Ollenbock Escort ------------------------------------------------------------------

#[test]
fn ollenbock_escort_protects_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[OLLENBOCK_ESCORT, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let escort = s.find_on_battlefield(P0, &OLLENBOCK_ESCORT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, escort, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            escort,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "needs a +1/+1 counter"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            escort,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &OLLENBOCK_ESCORT).is_some());
    assert!(
        s.has_keyword(bears, Keyword::Lifelink) && s.has_keyword(bears, Keyword::Indestructible)
    );
}

// ----- Panicked Bystander // Cackling Culprit --------------------------------------------

#[test]
fn panicked_bystander_gains_life_for_dying_creatures_and_transforms_after_three() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SANCTIFY])
        .battlefield(P0, &[PANICKED_BYSTANDER_CACKLING_CULPRIT, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bystander = s
        .find_on_battlefield(P0, &PANICKED_BYSTANDER_CACKLING_CULPRIT)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    // Sanctify's 3 life makes four this turn: it transforms at the end step.
    let s = finish(cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(orni)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = finish(s);
    assert_eq!(face_name(&s, bystander), "Cackling Culprit");
    assert_eq!(pt(&s, bystander), (Some(3), Some(5)));
}

// ----- Piercing Light --------------------------------------------------------------------

#[test]
fn piercing_light_hits_only_attackers_and_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[PIERCING_LIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PIERCING_LIGHT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking yet"
    );
    let s = attack(&s, P0, &[bears], P1);
    let s = finish(s);
    assert!(
        try_cast(
            &s,
            P0,
            &PIERCING_LIGHT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIERCING_LIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Resistance Squad ------------------------------------------------------------------

#[test]
fn resistance_squad_draws_only_with_another_human() {
    for (board, draws) in [(vec![RESISTANCE_SQUAD], 1usize), (vec![BEAR_CUB], 0)] {
        let s = Scenario::new()
            .hand(P0, &[RESISTANCE_SQUAD])
            .battlefield(P0, &board)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 3)
            .build();
        let s = finish(resolve_top(&cast(
            &s,
            P0,
            &RESISTANCE_SQUAD,
            vec![],
            Payment::from_pool(),
        )));
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

// ----- Sanctify --------------------------------------------------------------------------

#[test]
fn sanctify_destroys_an_artifact_or_enchantment_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[SANCTIFY])
        .battlefield(P1, &[SIGARDAS_SUMMONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pac = s.find_on_battlefield(P1, &SIGARDAS_SUMMONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SANCTIFY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(pac)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SIGARDAS_SUMMONS).is_some());
    assert_eq!(s.player(P0).life, 23);
}

// ----- Sigarda's Imprisonment and Summons ------------------------------------------------

#[test]
fn sigardas_imprisonment_stops_a_creature_and_can_exile_it_for_a_blood_token() {
    let s = Scenario::new()
        .hand(P0, &[SIGARDAS_IMPRISONMENT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 8)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGARDAS_IMPRISONMENT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &SIGARDAS_IMPRISONMENT).unwrap();
    let i = ability_index(&s, aura, "Exile enchanted creature");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(count_of(&s, P0, "Blood Token"), 1);
}

#[test]
fn sigardas_summons_makes_creatures_with_counters_flying_angels() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDAS_SUMMONS, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        pt(&s, bears),
        (Some(5), Some(5)),
        "4/4 base plus the counter"
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.characteristics(bears).unwrap().has_subtype("Angel"));
    assert!(!s.has_keyword(cub, Keyword::Flying));
    assert_eq!(pt(&s, cub), (Some(2), Some(2)));
}

// ----- Supernatural Rescue ---------------------------------------------------------------

#[test]
fn supernatural_rescue_taps_two_creatures_and_has_flash_with_a_spirit() {
    let build = |spirit: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[SUPERNATURAL_RESCUE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
            .mana(P0, ManaType::White, 4);
        if spirit {
            sc = sc.battlefield(P0, &[DAWNHART_GEIST]);
        }
        sc.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &SUPERNATURAL_RESCUE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant), Target::Object(cub)]);
    let s = finish(s);
    assert!(s.object(giant).unwrap().tapped && s.object(cub).unwrap().tapped);
    assert_eq!(pt(&s, bears), (Some(3), Some(4)));
    // Flash with a Spirit: castable on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SUPERNATURAL_RESCUE])
        .battlefield(P0, &[GRIZZLY_BEARS, DAWNHART_GEIST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SUPERNATURAL_RESCUE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Traveling Minister ----------------------------------------------------------------

#[test]
fn traveling_minister_pumps_and_gains_life_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAVELING_MINISTER, GRIZZLY_BEARS])
        .build();
    let minister = s.find_on_battlefield(P0, &TRAVELING_MINISTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, minister, "Target creature gets +1/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            minister,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.player(P0).life, 21);
}

// ----- Unholy Officiant ------------------------------------------------------------------

#[test]
fn unholy_officiant_grows_for_five_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[UNHOLY_OFFICIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let officiant = s.find_on_battlefield(P0, &UNHOLY_OFFICIANT).unwrap();
    assert!(s.has_keyword(officiant, Keyword::Vigilance));
    let i = ability_index(&s, officiant, "counter");
    let s = resolve_top(&activate(&s, P0, officiant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, officiant), (Some(2), Some(3)));
}

// ----- Vampire Slayer --------------------------------------------------------------------

#[test]
fn vampire_slayer_destroys_a_vampire_it_damages() {
    let vampire = CardDefinition::creature(
        OracleId::new("test-big-vampire"),
        "Big Vampire",
        "{3}",
        &["Vampire"],
        1,
        5,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRE_SLAYER])
        .permanent(P1, vampire)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let slayer = s.find_on_battlefield(P0, &VAMPIRE_SLAYER).unwrap();
    let big = s.find_on_battlefield_named(P1, "Big Vampire").unwrap();
    let s = attack(&s, P0, &[slayer], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, big, slayer);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && !n.stack.is_empty()
    });
    let s = finish(s);
    // 2 damage doesn't kill a 1/5; the trigger does.
    assert!(s.find_on_battlefield_named(P1, "Big Vampire").is_none());
    assert!(s.find_on_battlefield(P0, &VAMPIRE_SLAYER).is_some());
}

// ----- Voice of the Blessed --------------------------------------------------------------

#[test]
fn voice_of_the_blessed_grows_with_life_and_gains_abilities() {
    let s = Scenario::new()
        .hand(P0, &[SANCTIFY])
        .battlefield(P0, &[VOICE_OF_THE_BLESSED])
        .battlefield(P1, &[ORNITHOPTER])
        .counters(P0, &VOICE_OF_THE_BLESSED, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let voice = s.find_on_battlefield(P0, &VOICE_OF_THE_BLESSED).unwrap();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(!s.has_keyword(voice, Keyword::Flying));
    let s = finish(cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(orni)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, voice), 4);
    assert!(s.has_keyword(voice, Keyword::Flying) && s.has_keyword(voice, Keyword::Vigilance));
    assert!(!s.has_keyword(voice, Keyword::Indestructible));
    let s = Scenario::new()
        .battlefield(P0, &[VOICE_OF_THE_BLESSED])
        .counters(P0, &VOICE_OF_THE_BLESSED, CounterKind::PlusOnePlusOne, 10)
        .build();
    let voice = s.find_on_battlefield(P0, &VOICE_OF_THE_BLESSED).unwrap();
    assert!(s.has_keyword(voice, Keyword::Indestructible));
}

// ----- Wedding Announcement // Wedding Festivity -----------------------------------------

#[test]
fn wedding_announcement_makes_humans_or_draws_and_becomes_an_anthem() {
    let s = Scenario::new()
        .battlefield(P0, &[WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let wedding = s
        .find_on_battlefield(P0, &WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY)
        .unwrap();
    let end_step = |s: &GameState, turn: u32| {
        let s = advance_until(s, |n| {
            n.turn.number == turn && n.turn.step == Step::End && !n.stack.is_empty()
        });
        finish(s)
    };
    // No attack: a Human token and an invitation counter.
    let s = end_step(&s, 1);
    assert_eq!(count_of(&s, P0, "Human Token"), 1);
    assert_eq!(
        s.object(wedding)
            .unwrap()
            .counter(&CounterKind::Named("invitation".into())),
        1
    );
    let s = end_step(&s, 3);
    let s = end_step(&s, 5);
    assert_eq!(
        face_name(&s, wedding),
        "Wedding Festivity",
        "three counters transform it"
    );
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert_eq!(pt(&s, human), (Some(2), Some(2)));
}

/// "If you attacked with two or more creatures this turn": in whichever of
/// its combats, each once.
#[test]
fn wedding_announcement_counts_the_attackers_of_every_combat() {
    let again = CardDefinition::sorcery(OracleId::new("test-again"), "Again", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature().you_control())),
            Effect::additional_combat_and_main_phase(),
        ]),
    );
    for (second, cards) in [(0, 0), (1, 1)] {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[
                    WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY,
                    BEAR_CUB,
                    GRIZZLY_BEARS,
                ],
            )
            .card_in_hand(P0, again.clone())
            .unknown_library(P0, 6)
            .build();
        let ids = [&BEAR_CUB, &GRIZZLY_BEARS].map(|c| s.find_on_battlefield(P0, c).unwrap());
        let s = attack(&to_declare_attackers(&s), P0, &ids[..1], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let card = s.find_in_hand_named(P0, "Again").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let s = attack(&to_declare_attackers(&s), P0, &[ids[second]], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = finish(s);
        assert_eq!(s.player(P0).hand.len(), cards);
        assert_eq!(count_of(&s, P0, "Human Token"), 1 - cards);
    }
}

// ----- Welcoming Vampire -----------------------------------------------------------------

#[test]
fn welcoming_vampire_draws_once_each_turn_for_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[WELCOMING_VAMPIRE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 10)
        .build();
    let s = finish(cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = finish(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2, "no second draw this turn");
    let s = Scenario::new()
        .hand(P0, &[HILL_GIANT])
        .battlefield(P0, &[WELCOMING_VAMPIRE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = finish(cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0, "power 3 doesn't count");
}

// ----- Disturb cards ---------------------------------------------------------------------

#[test]
fn distracting_geist_taps_on_attack_and_returns_as_an_aura_that_does_the_same() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DISTRACTING_GEIST_CLEVER_DISTRACTION])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let geist = s
        .find_on_battlefield(P0, &DISTRACTING_GEIST_CLEVER_DISTRACTION)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[geist], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = finish(s);
    assert!(s.object(giant).unwrap().tapped);

    // Disturb: an Aura granting the same attack trigger.
    let s = Scenario::new()
        .graveyard(P0, &[DISTRACTING_GEIST_CLEVER_DISTRACTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s
        .find_in_graveyard(P0, &DISTRACTING_GEIST_CLEVER_DISTRACTION)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bears)], disturb()).unwrap());
    let aura = s
        .find_on_battlefield(P0, &DISTRACTING_GEIST_CLEVER_DISTRACTION)
        .unwrap();
    assert_eq!(face_name(&s, aura), "Clever Distraction");
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

#[test]
fn drogskol_infantry_and_twinblade_geist_return_as_auras() {
    let s = Scenario::new()
        .graveyard(P0, &[DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s
        .find_in_graveyard(P0, &DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bears)], disturb()).unwrap());
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));

    let s = Scenario::new()
        .graveyard(P0, &[TWINBLADE_GEIST_TWINBLADE_INVOCATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s
        .find_in_graveyard(P0, &TWINBLADE_GEIST_TWINBLADE_INVOCATION)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bears)], disturb()).unwrap());
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

#[test]
fn a_disturb_aura_is_exiled_instead_of_going_to_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS])
        .hand(P0, &[SANCTIFY])
        .battlefield(P0, &[SPINED_KAROK])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s
        .find_in_graveyard(P0, &DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS)
        .unwrap();
    let karok = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(karok)], disturb()).unwrap());
    let aura = s
        .find_on_battlefield(P0, &DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SANCTIFY,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS)
            .is_none()
    );
    let _ = exiled(&s, &DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS);
}

#[test]
fn faithbound_judge_collects_judgment_counters_and_comes_back_as_sinners_judgment() {
    let s = Scenario::new()
        .battlefield(P0, &[FAITHBOUND_JUDGE_SINNERS_JUDGMENT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let judge = s
        .find_on_battlefield(P0, &FAITHBOUND_JUDGE_SINNERS_JUDGMENT)
        .unwrap();
    assert!(s.has_keyword(judge, Keyword::Defender));
    let judgment = CounterKind::Named("judgment".into());
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let s = finish(s);
    assert_eq!(s.object(judge).unwrap().counter(&judgment), 1);
    let s = advance_until(&s, |n| n.turn.number == 5 && n.turn.step == Step::Upkeep);
    let s = finish(s);
    let s = advance_until(&s, |n| n.turn.number == 7 && n.turn.step == Step::Upkeep);
    let s = finish(s);
    assert_eq!(s.object(judge).unwrap().counter(&judgment), 3);

    // Sinner's Judgment: the third counter loses the game for the enchanted player.
    let s = Scenario::new()
        .graveyard(P0, &[FAITHBOUND_JUDGE_SINNERS_JUDGMENT])
        .mana(P0, ManaType::White, 7)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s
        .find_in_graveyard(P0, &FAITHBOUND_JUDGE_SINNERS_JUDGMENT)
        .unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], disturb()).unwrap());
    let aura = s
        .find_on_battlefield(P0, &FAITHBOUND_JUDGE_SINNERS_JUDGMENT)
        .unwrap();
    assert_eq!(face_name(&s, aura), "Sinner's Judgment");
    let mut s = s;
    for turn in [3, 5, 7] {
        s = advance_until(&s, |n| {
            n.turn.number == turn && n.turn.step == Step::Upkeep && !n.stack.is_empty()
        });
        s = finish(s);
    }
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

#[test]
fn katilda_is_as_big_as_your_spirits_and_enchantments_and_returns_as_an_aura() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN,
                SIGARDAS_SUMMONS,
                DAWNHART_GEIST,
            ],
        )
        .build();
    let katilda = s
        .find_on_battlefield(P0, &KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN)
        .unwrap();
    // Katilda herself, the Pacifism and the Geist.
    assert_eq!(pt(&s, katilda), (Some(3), Some(3)));
    assert!(s.has_keyword(katilda, Keyword::Flying) && s.has_keyword(katilda, Keyword::Lifelink));

    let s = Scenario::new()
        .graveyard(P0, &[KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN])
        .battlefield(P0, &[GRIZZLY_BEARS, DAWNHART_GEIST])
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s
        .find_in_graveyard(P0, &KATILDA_DAWNHART_MARTYR_KATILDAS_RISING_DAWN)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = finish(cast_from(&s, P0, card, vec![Target::Object(bears)], disturb()).unwrap());
    // The Geist and the Aura itself: +2/+2.
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying) && s.has_keyword(bears, Keyword::Lifelink));
}

/// Gryff Rider: flying, training (rule 702.149a): attacking with a Hill
/// Giant, it gets a +1/+1 counter.
#[test]
fn gryff_rider_trains_attacking_with_a_bigger_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRYFF_RIDER, HILL_GIANT])
        .build();
    let rider = s.find_on_battlefield(P0, &GRYFF_RIDER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(rider, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[rider, giant], P1));
    assert_eq!(s.power(rider), Some(3));
}

fn cleaving() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Cleave),
        ..Payment::from_pool()
    }
}

/// Fierce Retribution: "Destroy target [attacking] creature." with cleave
/// {5}{W} (rule 702.148): cleaved, any creature.
#[test]
fn fierce_retribution_cleaved_destroys_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[FIERCE_RETRIBUTION])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &FIERCE_RETRIBUTION).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(giant)], cleaving()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Lantern Flare: X damage and X life; X is the number of creatures you
/// control, or, cleaved ({X}{R}{W}), the X paid.
#[test]
fn lantern_flare_counts_creatures_or_takes_x_cleaved() {
    let s = Scenario::new()
        .hand(P0, &[LANTERN_FLARE])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &LANTERN_FLARE).unwrap();
    let plain = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plain.object(giant).unwrap().damage, 2);
    assert_eq!(plain.player(P0).life, 22);
    let cleaved = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant)])
            .x(3)
            .payment(cleaving())
            .build(),
    ));
    assert!(cleaved.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(cleaved.player(P0).life, 23);
}

// ----- Training, Hopeful Initiate, Parish-Blade Trainee, Savior of Ollenbock, Gryffwing Cavalry

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn doom_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

#[test]
fn gryffwing_cavalry_may_pay_to_give_an_attacker_flying() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRYFFWING_CAVALRY, HILL_GIANT])
            .mana(P0, ManaType::White, 2)
            .build();
        let cav = s.find_on_battlefield(P0, &GRYFFWING_CAVALRY).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        assert!(s.has_keyword(cav, Keyword::Flying));
        let s = attack(&s, P0, &[cav, giant], P1);
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(cav)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature without flying"
        );
        let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        let s = settle(&s);
        let s = pay(
            &s,
            P0,
            if pay_it {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = settle(&s);
        assert_eq!(s.has_keyword(giant, Keyword::Flying), pay_it);
        assert_eq!(
            counters_on(&s, cav),
            1,
            "the Giant has greater power: it trains"
        );
    }
}

#[test]
fn hopeful_initiate_trains_and_removes_counters_to_destroy() {
    let train = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HOPEFUL_INITIATE, HILL_GIANT])
        .build();
    let init = train.find_on_battlefield(P0, &HOPEFUL_INITIATE).unwrap();
    let giant = train.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let trained = settle(&attack(&train, P0, &[init, giant], P1));
    assert_eq!(counters_on(&trained, init), 1, "training");

    let s = Scenario::new()
        .battlefield(P0, &[HOPEFUL_INITIATE])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let init = s.find_on_battlefield(P0, &HOPEFUL_INITIATE).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, init, "Remove two");
    let mut s = s;
    s.object_mut(init)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 2);
    let pay_counters = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            init,
            CounterKind::PlusOnePlusOne,
            2,
        )])],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            init,
            i,
            vec![Target::Object(bears)],
            pay_counters.clone()
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let s =
        settle(&activate(&s, P0, init, i, vec![Target::Object(thopter)], pay_counters).unwrap());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(counters_on(&s, init), 0);
}

#[test]
fn parish_blade_trainee_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PARISH_BLADE_TRAINEE, GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .build();
    let trainee = s.find_on_battlefield(P0, &PARISH_BLADE_TRAINEE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(trainee)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 2);
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(trainee)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(counters_on(&s, bears), 2);
}

#[test]
fn savior_of_ollenbock_exiles_when_it_trains_and_returns_them_when_it_leaves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVIOR_OF_OLLENBOCK, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .build();
    let savior = s.find_on_battlefield(P0, &SAVIOR_OF_OLLENBOCK).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[savior, giant], P1);
    let mut s = settle(&s);
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    }
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    // The Savior leaves: the exiled card comes back under its owner's control.
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(savior)],
        Payment::default(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Supernatural Rescue: "as long as you control a Spirit" counts a
/// noncreature Spirit permanent (a changeling artifact).
#[test]
fn supernatural_rescue_has_flash_with_a_noncreature_spirit() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SUPERNATURAL_RESCUE])
        .battlefield(P0, &[GRIZZLY_BEARS, FIRDOCH_CORE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SUPERNATURAL_RESCUE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// By Invitation Only (ruling; 101.4): each player chooses, then all the
/// chosen creatures are sacrificed at the same time: one event.
#[test]
fn by_invitation_only_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[BY_INVITATION_ONLY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BY_INVITATION_ONLY,
        vec![],
        Payment::from_pool(),
    ));
    let s = sweep_drive(&option(&s, P0, 1));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}
