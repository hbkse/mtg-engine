//! Behaviour tests for the white cards of Commander Legends (CMR).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The player's permanents with that name.
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn targets(ids: &[ObjectId]) -> Vec<Target> {
    ids.iter().map(|id| Target::Object(*id)).collect()
}

// ----- Anointer of Valor -----

/// Any creature attacking, an opponent's too: pay {3} once for a counter,
/// put by a second trigger, or don't.
#[test]
fn anointer_of_valor_pays_for_a_counter_on_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANOINTER_OF_VALOR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P1, &[bears, giant], P0);
    assert_eq!(s.stack.len(), 2, "one for each attacker");
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.stack.len(), 1);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "a reflexive trigger");
    assert_eq!(pt(&s, bears).0 + pt(&s, giant).0, 5);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears).0 + pt(&s, giant).0, 6);
    let s = resolve_top(&s);
    let s = resolve_top(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((3, 3), (4, 4)));
    assert!(s.stack.is_empty());
}

// ----- Armored Skyhunter -----

/// Skyhunter's trigger over a library, waiting for a card to be chosen (if
/// there is one), and the cards offered.
fn skyhunter(library: &[OracleId], enemies: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARMORED_SKYHUNTER, BEAR_CUB])
        .battlefield(P1, enemies)
        .library(P0, library)
        .build();
    let hunter = bf(&s, P0, &ARMORED_SKYHUNTER);
    let s = resolve_top(&attack(&s, P0, &[hunter], P1));
    let offered = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates,
        None => vec![],
        other => panic!("{other:?}"),
    };
    (s, offered)
}

#[test]
fn armored_skyhunter_puts_an_equipment_down_and_may_attach_it() {
    let library = [
        FOREST,
        BONESPLITTER,
        SOL_RING,
        HILL_GIANT,
        FOREST,
        FOREST,
        LEONIN_SCIMITAR,
    ];
    let (s, offered) = skyhunter(&library, &[GRIZZLY_BEARS]);
    let axe = find_in_library(&s, P0, &BONESPLITTER).unwrap();
    assert_eq!(offered, [axe], "an Equipment among the top six");
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none() && none.stack.is_empty());
    assert_eq!(none.player(P0).library.len(), 7);
    let s = choose(&s, P0, vec![axe]);
    let (cub, hunter) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &ARMORED_SKYHUNTER));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "creatures you control");
    assert!(candidates.contains(&cub) && candidates.contains(&hunter));
    let unattached = choose(&s, P0, vec![]);
    let axe = bf(&unattached, P0, &BONESPLITTER);
    assert_eq!(unattached.object(axe).unwrap().attached_to, None);
    let s = choose(&s, P0, vec![cub]);
    let axe = bf(&s, P0, &BONESPLITTER);
    assert_eq!(s.object(axe).unwrap().attached_to, Some(cub));
    assert_eq!(s.player(P0).library.len(), 6);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Leonin Scimitar");
}

/// Ruling: the Aura doesn't target, so it can enchant an opponent's
/// permanent with hexproof; nothing is attached a second time.
#[test]
fn armored_skyhunter_puts_an_aura_on_anything_it_can_enchant() {
    let (s, offered) = skyhunter(&[PACIFISM, FOREST], &[SLIPPERY_BOGLE]);
    let bogle = bf(&s, P1, &SLIPPERY_BOGLE);
    let s = choose(&s, P0, offered);
    let Some(Decision::ChooseEnchanted { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending);
    };
    assert!(candidates.contains(&bogle));
    let s = choose(&s, P0, vec![bogle]);
    let aura = bf(&s, P0, &PACIFISM);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bogle));
    assert!(s.pending.is_none(), "{:?}", s.pending);
}

/// Ruling: an Aura that can't be attached to anything can't be chosen.
#[test]
fn armored_skyhunter_cant_choose_an_aura_with_nothing_to_enchant() {
    let (s, offered) = skyhunter(&[ANIMATE_DEAD, WILD_GROWTH, FOREST], &[]);
    assert!(
        offered.is_empty(),
        "no creature card in a graveyard, no land"
    );
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Livio, Oathsworn Sentinel -----

fn livio(victim: PlayerId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[LIVIO_OATHSWORN_SENTINEL, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let id = match victim {
        P0 => bf(&s, P0, &BEAR_CUB),
        _ => bf(&s, P1, &GRIZZLY_BEARS),
    };
    let own = bf(&s, P0, &LIVIO_OATHSWORN_SENTINEL);
    let choose = |t| use_ability(&s, P0, &LIVIO_OATHSWORN_SENTINEL, "{1}{W}", targets(&[t]));
    assert!(choose(own).is_err(), "another creature");
    (resolve_top(&choose(id).unwrap()), id)
}

/// The creature's controller decides.
#[test]
fn livio_lets_the_creatures_controller_exile_it() {
    for victim in [P0, P1] {
        let (s, id) = livio(victim);
        assert_eq!(s.pending.as_ref().unwrap().player(), victim);
        let kept = option(&s, victim, 0);
        assert!(kept.object(id).unwrap().is_on_battlefield());
        let s = option(&s, victim, 1);
        let card = exiled_owned_by(&s, victim)[0];
        let aegis = CounterKind::Named("aegis".to_string());
        assert_eq!(s.object(card).unwrap().counter(&aegis), 1);
    }
}

/// Everything with an aegis counter returns under its owner's control, what
/// another Livio exiled too; a card without one stays.
#[test]
fn livio_returns_every_card_with_an_aegis_counter() {
    let (s, _) = livio(P1);
    let s = option(&s, P1, 1);
    let aegis = CounterKind::Named("aegis".to_string());
    let s = Scenario::new()
        .exile(P0, &[HILL_GIANT, STORM_CROW])
        .counters(P0, &HILL_GIANT, aegis, 1)
        .mana(P0, ManaType::White, 3)
        .add_to(&s);
    let s = use_ability(&s, P0, &LIVIO_OATHSWORN_SENTINEL, "{2}{W}", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    exiled(&s, &STORM_CROW);
}

// ----- Promise of Tomorrow -----

fn end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some())
}

/// Returns the exiled cards under your control, whoever owns them; not
/// while you control a creature.
#[test]
fn promise_of_tomorrow_returns_your_creatures_once_you_have_none() {
    let start = |more: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[PROMISE_OF_TOMORROW, BEAR_CUB])
            .battlefield(P0, more)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = resolve_stack(&play(&s, P0, &SHOCK, targets(&[cub])));
        exiled(&s, &BEAR_CUB);
        end_step(&s)
    };
    let s = start(&[]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &PROMISE_OF_TOMORROW).is_some());
    let s = start(&[HILL_GIANT]);
    assert!(s.stack.is_empty());
    exiled(&s, &BEAR_CUB);
}

/// Rulings: with two, one exiles the card and only it can return it; once it
/// has, the other's ability does nothing.
#[test]
fn promise_of_tomorrow_twice_exiles_and_returns_each_card_once() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[PROMISE_OF_TOMORROW, PROMISE_OF_TOMORROW, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(exiled_owned_by(&s, P1).is_empty());
    let s = end_step(&s);
    assert_eq!(s.stack.len(), 2);
    // Whichever resolves first is sacrificed; the other only if the first
    // brought nothing back.
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let left = s.find_all_on_battlefield(P0, &PROMISE_OF_TOMORROW).len();
    let gone = all_in_graveyard(&s, &PROMISE_OF_TOMORROW);
    assert_eq!(left + gone, 2);
    assert!(gone >= 1);
}

fn all_in_graveyard(s: &GameState, card: &OracleId) -> usize {
    let graveyard = &s.player(P0).graveyard;
    graveyard
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .count()
}

// ----- Radiant, Serra Archangel -----

#[test]
fn radiant_taps_another_flier_for_protection() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, SHOCK])
        .battlefield(P0, &[RADIANT_SERRA_ARCHANGEL, STORM_CROW, BEAR_CUB])
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let radiant = bf(&s, P0, &RADIANT_SERRA_ARCHANGEL);
    let i = ability_index(&s, radiant, "Tap another");
    let tap = |id| activate(&s, P0, radiant, i, vec![], tapping(&[id]));
    assert!(tap(radiant).is_err(), "another");
    assert!(tap(bf(&s, P0, &BEAR_CUB)).is_err(), "with flying");
    assert!(tap(bf(&s, P0, &SERRA_ANGEL)).is_err(), "untapped");
    let s = resolve_top(&tap(bf(&s, P0, &STORM_CROW)).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Color,
            ..
        })
    ));
    // White, blue, black, red, green.
    let shock = |s: &GameState| try_cast(s, P0, &SHOCK, targets(&[radiant]), Payment::from_pool());
    assert!(shock(&option(&s, P0, 3)).is_err());
    assert!(shock(&option(&s, P0, 4)).is_ok());
}

// ----- Seraphic Greatsword -----

fn greatsword(yours: i32, theirs: i32) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .life(P0, yours)
        .life(P1, theirs)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[JACE_BELEREN])
        .attached(P0, &SERAPHIC_GREATSWORD, P0, &BEAR_CUB)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, cub), (4, 4));
    s
}

#[test]
fn seraphic_greatsword_makes_an_attacking_angel_against_the_most_life() {
    for (yours, theirs, makes) in [(20, 21, true), (20, 20, true), (21, 20, false)] {
        let s = Scenario::new()
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .add_to(&greatsword(yours, theirs));
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = attack(&s, P0, &[cub], P1);
        assert_eq!(s.stack.len(), usize::from(makes));
        if !makes {
            continue;
        }
        // Ruling: life totals don't matter once it has triggered.
        let s = act(&s, GameAction::pass(P0));
        let s = play(&s, P1, &SHOCK, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        let angels = all_named(&s, P0, "Angel Token");
        assert_eq!(angels.len(), 1);
        let angel = s.object(angels[0]).unwrap();
        assert!(angel.tapped);
        assert_eq!(angel.attacking, Some(AttackTarget::Player(P1)));
        assert_eq!(pt(&s, angels[0]), (4, 4));
        assert!(s.stack.is_empty());
    }
}

/// The Equipment and the creature both gone, the Angel still attacks.
#[test]
fn seraphic_greatswords_angel_attacks_once_the_sword_is_gone() {
    let s = Scenario::new()
        .hand(P1, &[SHATTER, MURDER])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Black, 3)
        .add_to(&greatsword(20, 20));
    let (cub, sword) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SERAPHIC_GREATSWORD));
    let s = act(&attack(&s, P0, &[cub], P1), GameAction::pass(P0));
    let shatter = Payment {
        pool: Some(vec![0, 1]),
        ..Payment::default()
    };
    let s = cast(&s, P1, &SHATTER, targets(&[sword]), shatter);
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let s = play(&s, P1, &MURDER, targets(&[cub]));
    let s = resolve_top(&s);
    let angel = all_named(&s, P0, "Angel Token")[0];
    let attacking = s.object(angel).unwrap().attacking;
    assert_eq!(attacking, Some(AttackTarget::Player(P1)));
}

/// Ruling: attacking that player's planeswalker doesn't trigger it.
#[test]
fn seraphic_greatsword_ignores_an_attack_on_a_planeswalker() {
    let s = greatsword(20, 25);
    let cub = bf(&s, P0, &BEAR_CUB);
    let jace = AttackDeclaration {
        attacker: cub,
        target: AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN)),
    };
    let s = act(&s, GameAction::declare_attackers(P0, vec![jace]).build());
    assert!(s.stack.is_empty());
}

// ----- Slash the Ranks -----

#[test]
fn slash_the_ranks_destroys_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[SLASH_THE_RANKS])
        .battlefield(P0, &[BEAR_CUB, SOL_RING])
        .battlefield(P1, &[LIVIO_OATHSWORN_SENTINEL, JACE_BELEREN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = play(&s, P0, &SLASH_THE_RANKS, vec![]);
    let left: Vec<&str> = s.permanents().map(|o| o.card.name.as_str()).collect();
    assert_eq!(left, ["Sol Ring"]);
}

// ----- Timely Ward -----

/// It has no flash for a creature that isn't a commander.
#[test]
fn timely_ward_gives_indestructible_at_sorcery_speed() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .hand(P0, &[TIMELY_WARD, WRATH_OF_GOD])
            .battlefield(P0, &[LIVIO_OATHSWORN_SENTINEL, BEAR_CUB])
            .mana(P0, ManaType::White, 7)
            .build();
        let livio = bf(&s, P0, &LIVIO_OATHSWORN_SENTINEL);
        if active == P1 {
            let s = act(&s, GameAction::pass(P1));
            let pay = Payment::from_pool();
            assert!(try_cast(&s, P0, &TIMELY_WARD, targets(&[livio]), pay).is_err());
            continue;
        }
        let s = play(&s, P0, &TIMELY_WARD, targets(&[livio]));
        let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
        assert!(s.object(livio).unwrap().is_on_battlefield());
        assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    }
}

// ----- Triumphant Reckoning -----

/// The Aura's enchanted permanent is chosen among those already there; one
/// with nothing to enchant stays in the graveyard.
#[test]
fn triumphant_reckoning_returns_artifacts_enchantments_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[TRIUMPHANT_RECKONING])
        .graveyard(
            P0,
            &[
                SOL_RING,
                GLORIOUS_ANTHEM,
                JACE_BELEREN,
                BEAR_CUB,
                FOREST,
                PACIFISM,
                MEMNITE,
                WILD_GROWTH,
            ],
        )
        .graveyard(P1, &[MOX_RUBY])
        .battlefield(P1, &[SLIPPERY_BOGLE])
        .mana(P0, ManaType::White, 9)
        .build();
    let bogle = bf(&s, P1, &SLIPPERY_BOGLE);
    let mut s = play(&s, P0, &TRIUMPHANT_RECKONING, vec![]);
    if let Some(Decision::ChooseEnchanted { candidates, .. }) = s.pending.clone() {
        assert_eq!(candidates, [bogle]);
        s = choose(&s, P0, vec![bogle]);
    }
    for back in [SOL_RING, GLORIOUS_ANTHEM, JACE_BELEREN, MEMNITE] {
        bf(&s, P0, &back);
    }
    let aura = bf(&s, P0, &PACIFISM);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bogle));
    for stays in [BEAR_CUB, FOREST, WILD_GROWTH] {
        assert!(s.find_in_graveyard(P0, &stays).is_some());
    }
    assert!(s.find_in_graveyard(P1, &MOX_RUBY).is_some());
}

// ----- Rebbec, Architect of Ascension -----

/// Ruling: {X} of a spell is the number chosen, 0 for an artifact.
#[test]
fn rebbec_protects_artifacts_from_their_mana_values() {
    let table = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[REBBEC_ARCHITECT_OF_ASCENSION, SOL_RING])
            .battlefield(P0, others)
            .hand(P1, &[SHATTER, DISENCHANT])
            .mana(P1, ManaType::Red, 5)
            .mana(P1, ManaType::White, 5)
            .active_player(P1)
            .build()
    };
    let shatter = |s: &GameState| {
        let ring = vec![Target::Object(bf(s, P0, &SOL_RING))];
        let card = s.find_in_hand(P1, &SHATTER).unwrap();
        cast_from(s, P1, card, ring, Payment::from_pool()).is_ok()
    };
    assert!(shatter(&table(&[])), "mana value 1 only");
    assert!(shatter(&table(&[MEMNITE])));
    assert!(!shatter(&table(&[MEMNITE, FELLWAR_STONE])));
    let rebbec = |s: &GameState| bf(s, P0, &REBBEC_ARCHITECT_OF_ASCENSION);
    let s = table(&[FELLWAR_STONE]);
    let protected = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    };
    assert!(protected(bf(&s, P0, &SOL_RING)));
    assert!(!protected(rebbec(&s)), "not an artifact");
}

/// Damage is dealt all the same: a source with lifelink still gains its
/// controller life, and the creature takes the crown, after which damage
/// costs life again (rules 120.3a, 726.2).
#[test]
fn archon_of_coronation_makes_damage_cost_the_monarch_no_life() {
    let s = Scenario::new()
        .hand(P0, &[ARCHON_OF_CORONATION])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 6)
        .battlefield(P1, &[CHILD_OF_NIGHT, MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &ARCHON_OF_CORONATION, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P0));
    let shock = |s: &GameState, p: PlayerId| {
        let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(s);
        resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(p)],
            Payment::from_pool(),
        ))
    };
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = shock(&s, P0);
    assert_eq!(s.player(P0).life, 20);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bf(&s, P1, &CHILD_OF_NIGHT)], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 22));
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P1));
    assert_eq!(shock(&s, P0).player(P0).life, 18);
}
