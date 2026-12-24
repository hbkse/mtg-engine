//! Neon Dynasty Commander (NEC): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many permanents with that name `player` controls (a token's name is
/// its subtypes plus "Token", rule 111.4).
fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name.trim_end_matches(" Token") == name)
        })
        .count()
}

/// Chishiro, the Shattered Blade: an Aura or Equipment entering under your
/// control makes a 2/2 red Spirit with menace; other permanents don't.
#[test]
fn chishiro_makes_spirits_for_auras_and_equipment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HOLY_STRENGTH, BONESPLITTER, SOL_RING])
        .battlefield(P0, &[CHISHIRO_THE_SHATTERED_BLADE])
        .build();
    let me = Target::Object(bf(&s, P0, &CHISHIRO_THE_SHATTERED_BLADE));
    let s = resolve_stack(&play(&s, P0, &SOL_RING, vec![]));
    assert_eq!(named_count(&s, P0, "Spirit"), 0);
    let s = resolve_stack(&play(&s, P0, &BONESPLITTER, vec![]));
    let s = resolve_stack(&play(&s, P0, &HOLY_STRENGTH, vec![me]));
    assert_eq!(named_count(&s, P0, "Spirit"), 2);
    let spirit = *s.battlefield.last().unwrap();
    assert!(s.has_keyword(spirit, Keyword::Menace));
    assert_eq!(pt(&s, spirit), (2, 2));
}

/// Chishiro's end step: a counter on each modified creature you control. An
/// opponent's Aura doesn't modify yours, their Equipment does (rulings).
#[test]
fn chishiro_puts_counters_on_modified_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CHISHIRO_THE_SHATTERED_BLADE,
                GRIZZLY_BEARS,
                HILL_GIANT,
                MEMNITE,
                LLANOWAR_ELVES,
            ],
        )
        .battlefield(P1, &[AIR_ELEMENTAL])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P1, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .attached(P1, &BONESPLITTER, P0, &MEMNITE)
        .counters(P0, &LLANOWAR_ELVES, CounterKind::Named("stun".into()), 1)
        .counters(P1, &AIR_ELEMENTAL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = through_end_step(&s);
    let plus = |p, card: &OracleId| {
        s.object(bf(&s, p, card))
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    for card in [GRIZZLY_BEARS, MEMNITE, LLANOWAR_ELVES] {
        assert_eq!(plus(P0, &card), 1);
    }
    for card in [HILL_GIANT, CHISHIRO_THE_SHATTERED_BLADE] {
        assert_eq!(plus(P0, &card), 0);
    }
    assert_eq!(plus(P1, &AIR_ELEMENTAL), 1, "not yours");
}

/// Kotori, Pilot Prodigy: your Vehicles have crew 2, and at the beginning of
/// combat an artifact creature of yours gains lifelink and vigilance.
#[test]
fn kotori_helps_vehicles() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KOTORI_PILOT_PRODIGY, SHORIKAI_GENESIS_ENGINE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SMUGGLERS_COPTER, MEMNITE])
        .build();
    let shorikai = bf(&s, P0, &SHORIKAI_GENESIS_ENGINE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, shorikai, "Crew 2");
    let s = resolve_top(&activate(&s, P0, shorikai, i, vec![], tapping(&[bears])).unwrap());
    assert!(s.is_creature(shorikai));
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    for wrong in [bf(&s, P1, &MEMNITE), bf(&s, P0, &KOTORI_PILOT_PRODIGY)] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shorikai)]));
    assert!(s.has_keyword(shorikai, Keyword::Lifelink));
    assert!(s.has_keyword(shorikai, Keyword::Vigilance));
}

/// Shorikai, Genesis Engine: draw two, discard one, and a Pilot, which crews
/// as though its power were 2 greater.
#[test]
fn shorikai_loots_and_makes_a_pilot() {
    let s = Scenario::new()
        .battlefield(P0, &[SHORIKAI_GENESIS_ENGINE, HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shorikai = bf(&s, P0, &SHORIKAI_GENESIS_ENGINE);
    assert!(!s.is_creature(shorikai));
    let s = use_ability(&s, P0, &SHORIKAI_GENESIS_ENGINE, "Draw two", vec![]);
    let s = resolve_top(&s.unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(named_count(&s, P0, "Pilot"), 1);
    let pilot = *s.battlefield.last().unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, shorikai, "Crew 8");
    let crew = |with: &[ObjectId]| activate(&s, P0, shorikai, i, vec![], tapping(with));
    assert!(crew(&[giant, bears]).is_err());
    let s = resolve_top(&crew(&[giant, bears, pilot]).unwrap());
    assert!(s.is_creature(shorikai));
    assert_eq!(pt(&s, shorikai), (8, 8));
}

/// Kaima, the Fractured Calm: at your end step, goads the opponents'
/// creatures your Auras enchant, with a +1/+1 counter for each; the goaded
/// ones are locked in, the Aura gone or not.
#[test]
fn kaima_goads_what_your_auras_enchant() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[KAIMA_THE_FRACTURED_CALM, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CORAL_MERFOLK, SERRA_ANGEL])
        .attached(P0, &HOLY_STRENGTH, P1, &GRIZZLY_BEARS)
        .attached(P0, &UNHOLY_STRENGTH, P1, &HILL_GIANT)
        .attached(P1, &HOLY_STRENGTH, P1, &CORAL_MERFOLK)
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .unknown_library(P1, 5)
        .build();
    let kaima = bf(&s, P0, &KAIMA_THE_FRACTURED_CALM);
    let s = through_end_step(&s);
    assert_eq!(pt(&s, kaima), (5, 5), "two goaded this way");
    let [bears, giant] = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P1, c));
    for id in [bears, giant] {
        assert_eq!(s.goaders(id), vec![P0]);
    }
    assert!(s.goaders(bf(&s, P1, &CORAL_MERFOLK)).is_empty());
    assert!(s.goaders(bf(&s, P1, &SERRA_ANGEL)).is_empty());
    assert!(s.goaders(bf(&s, P0, &BEAR_CUB)).is_empty());

    let s = Scenario::new()
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 2)
        .add_to(&s);
    let aura = s
        .permanents()
        .find(|o| o.attached_to == Some(bears))
        .unwrap()
        .id;
    let s = act(&s, GameAction::pass(P0));
    let s = play_with_priority(&s, P1, &DISENCHANT, Target::Object(aura));
    assert_eq!(s.goaders(bears), vec![P0]);
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.active_player, P1);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears, giant], P0).is_ok());
}

/// Casts the instant with the pool and resolves it.
fn play_with_priority(s: &GameState, p: PlayerId, card: &OracleId, target: Target) -> GameState {
    resolve_top(&cast(s, p, card, vec![target], Payment::from_pool()))
}

/// Kaima: nothing enchanted, no counter.
#[test]
fn kaima_without_auras_stays_small() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[KAIMA_THE_FRACTURED_CALM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = through_end_step(&s);
    assert_eq!(pt(&s, bf(&s, P0, &KAIMA_THE_FRACTURED_CALM)), (3, 3));
    assert!(s.goaders(bf(&s, P1, &GRIZZLY_BEARS)).is_empty());
}
