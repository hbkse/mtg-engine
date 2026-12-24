//! Ice Age (ICE): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Only basic lands of the first type change; snow stays; the two types
/// are different.
#[test]
fn illusionary_terrain_turns_one_basic_land_type_into_another() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSIONARY_TERRAIN])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[SNOW_COVERED_FOREST, TROPICAL_ISLAND, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILLUSIONARY_TERRAIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Forest");
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Forest".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Swamp");
    let of = |id: &OracleId| {
        s.characteristics(s.find_on_battlefield(P1, id).unwrap())
            .unwrap()
    };
    let snow = of(&SNOW_COVERED_FOREST);
    assert_eq!(snow.subtypes, vec!["Swamp".to_string()]);
    assert!(snow.supertypes.contains(&Supertype::Snow));
    assert_eq!(
        of(&TROPICAL_ISLAND).subtypes,
        vec!["Forest".to_string(), "Island".to_string()]
    );
    assert_eq!(of(&PLAINS).subtypes, vec!["Plains".to_string()]);
}

/// Snowfall: "Whenever an Island is tapped for mana, its controller may add
/// an additional {U}. If that Island is snow, its controller may add an
/// additional {U}{U} instead. Spend this mana only to pay cumulative upkeep
/// costs." Either player's Islands; it pays Snowfall's own upkeep, not a
/// spell.
#[test]
fn snowfall_adds_mana_for_cumulative_upkeep_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOWFALL, ISLAND, SNOW_COVERED_ISLAND])
        .battlefield(P1, &[ISLAND])
        .counters(P0, &SNOWFALL, CounterKind::age(), 2)
        .hand(P0, &[OPT])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let tap = |s: &GameState, p, card: &OracleId, additional| {
        let id = s.find_on_battlefield(p, card).unwrap();
        let payment = Payment {
            additional,
            ..Payment::default()
        };
        activate(s, p, id, 0, vec![], payment).unwrap()
    };
    let one = tap(&s, P0, &ISLAND, vec![]);
    assert_eq!(one.player(P0).mana_pool.total(), 2);
    let two = cast(&one, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(two.player(P0).mana_pool.total(), 1);
    assert!(two.player(P0).mana_pool.units[0].restriction.is_some());
    let snowfall = s.find_on_battlefield(P0, &SNOWFALL).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let declined = tap(
        &s,
        P0,
        &ISLAND,
        vec![AdditionalCost::DeclineTriggeredMana {
            source: island,
            by: snowfall,
        }],
    );
    assert_eq!(declined.player(P0).mana_pool.total(), 1);
    let theirs = tap(&act(&s, GameAction::pass(P0)), P1, &ISLAND, vec![]);
    assert_eq!(theirs.player(P1).mana_pool.total(), 2);
    assert_eq!(theirs.player(P0).mana_pool.total(), 0);
    // Three counters: the snow Island alone makes {U}{U}{U}.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let snowy = s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[snowy])));
    assert!(s.object(snowfall).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Balduvian Shaman: only your white enchantment without cumulative upkeep;
/// one color word changes and it gains the upkeep for good.
#[test]
fn balduvian_shaman_rewords_an_enchantment_and_adds_an_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_SHAMAN, KARMA, ENERGY_STORM, GRIZZLY_BEARS])
        .attached(P0, &BLACK_SCARAB, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let shaman = on(&s, P0, &BALDUVIAN_SHAMAN);
    let aim = |card: &OracleId| {
        activated(
            &s,
            P0,
            shaman,
            "Change the text",
            &[on(&s, P0, card)],
            vec![],
        )
    };
    assert!(aim(&ENERGY_STORM).is_err(), "it has cumulative upkeep");
    let s = resolve_top(&aim(&BLACK_SCARAB).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change, got {:?}", s.pending);
    };
    let words = (
        effect::TextWord::Color(Color::Black),
        effect::TextWord::Color(Color::Red),
    );
    let s = option(&s, P0, options.iter().position(|o| *o == words).unwrap());
    let scarab = on(&s, P0, &BLACK_SCARAB);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let red = Scenario::new().battlefield(P1, &[HILL_GIANT]).add_to(&s);
    assert_eq!((size(&s, bears), size(&red, bears)), ((2, 2), (4, 4)));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(scarab).is_none(), "its upkeep wasn't paid");
}

/// Balduvian Conjurer: a snow land becomes a 2/2 that's still a land.
#[test]
fn balduvian_conjurer_wakes_a_snow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_CONJURER, SNOW_COVERED_ISLAND, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let conjurer = on(&s, P0, &BALDUVIAN_CONJURER);
    let wake =
        |card: &OracleId| activated(&s, P0, conjurer, "Target snow", &[on(&s, P0, card)], vec![]);
    assert!(wake(&ISLAND).is_err());
    let s = resolve_top(&wake(&SNOW_COVERED_ISLAND).unwrap());
    let land = on(&s, P0, &SNOW_COVERED_ISLAND);
    assert_eq!(size(&s, land), (2, 2));
    assert!(
        s.characteristics(land)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(land), None);
}

/// Breath of Dreams gives green creatures, anyone's, cumulative upkeep {1}
/// for their controllers to pay.
#[test]
fn breath_of_dreams_taxes_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BREATH_OF_DREAMS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .unknown_library(P1, 9)
        .step(Step::PostcombatMain)
        .build();
    let s = next_upkeep(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forest = Payment::tap(&[on(&s, P1, &FOREST)]);
    assert!(
        pay(&s, P1, Some(forest))
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );
    assert!(
        pay(&s, P1, None)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
}

/// Dreams of the Dead: a white or black creature card comes back with
/// cumulative upkeep {2}, and is exiled whenever it would leave.
#[test]
fn dreams_of_the_dead_borrows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMS_OF_THE_DEAD])
        .graveyard(P0, &[SCATHE_ZOMBIES, HILL_GIANT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let dreams = on(&s, P0, &DREAMS_OF_THE_DEAD);
    let raise = |player, card: &OracleId| {
        let card = s.find_in_graveyard(player, card).unwrap();
        activated(&s, P0, dreams, "Return", &[card], vec![])
    };
    assert!(raise(P0, &HILL_GIANT).is_err());
    assert!(raise(P1, &SAVANNAH_LIONS).is_err());
    let s = resolve_top(&raise(P0, &SCATHE_ZOMBIES).unwrap());
    on(&s, P0, &SCATHE_ZOMBIES);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.find_in_graveyard(P0, &SCATHE_ZOMBIES).is_none());
    exiled(&s, &SCATHE_ZOMBIES);
}

/// Errant Minion: 2 damage, less the mana its creature's controller pays.
#[test]
fn errant_minion_deals_two_less_what_is_paid() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .attached(P0, &ERRANT_MINION, P1, &GRIZZLY_BEARS)
        .unknown_library(P1, 9)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&next_upkeep(&s));
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    for (n, life) in [(1, 19), (2, 20), (3, 20)] {
        let payment = Payment::tap(&forests[..n]).times(n as u32);
        assert_eq!(pay(&s, P1, Some(payment)).player(P1).life, life);
    }
    assert_eq!(pay(&s, P1, None).player(P1).life, 18);
}

/// Essence Flare: +2/+0, and a -0/-1 counter each upkeep of the enchanted
/// creature's controller, which stays.
#[test]
fn essence_flare_burns_the_creature_down() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &ESSENCE_FLARE, P1, &HILL_GIANT)
        .unknown_library(P1, 9)
        .step(Step::PostcombatMain)
        .build();
    let giant = on(&s, P1, &HILL_GIANT);
    assert_eq!(size(&s, giant), (5, 3));
    let s = resolve_top(&next_upkeep(&s));
    assert_eq!(size(&s, giant), (5, 2));
}

/// Iceberg enters with X ice counters, each worth {C}.
#[test]
fn iceberg_melts_into_mana() {
    let s = Scenario::new()
        .hand(P0, &[ICEBERG])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &ICEBERG, vec![], 2, Payment::from_pool()));
    let iceberg = on(&s, P0, &ICEBERG);
    let ice = |s: &GameState| {
        let counters = &s.object(iceberg).unwrap().counters;
        counters
            .get(&CounterKind::Named("ice".into()))
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(ice(&s), 2);
    let s = resolve_top(&activated(&s, P0, iceberg, "Put an ice", &[], vec![]).unwrap());
    assert_eq!((ice(&s), s.player(P0).mana_pool.total()), (3, 0));
    let s = activate(&s, P0, iceberg, 2, vec![], Payment::default()).unwrap();
    assert_eq!(ice(&s), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Icy Prison: gone unless any player, an opponent too, pays {3}; then the
/// creature comes back under its owner's control.
#[test]
fn icy_prison_holds_a_creature_while_someone_pays() {
    let s = Scenario::new()
        .hand(P0, &[ICY_PRISON])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &ICY_PRISON, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    exiled(&s, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    let forests = Payment::tap(&s.find_all_on_battlefield(P1, &FOREST));
    on(&pay(&s, P1, Some(forests)), P0, &ICY_PRISON);
    let s = pay(&s, P1, None);
    assert!(s.find_on_battlefield(P0, &ICY_PRISON).is_none());
    on(&resolve_top(&s), P1, &GRIZZLY_BEARS);
}

/// Illusionary Presence: landwalk of the land type chosen, this turn.
#[test]
fn illusionary_presence_walks_over_the_chosen_land_type() {
    for (land_type, blocked) in [("Forest", false), ("Swamp", true)] {
        let s = Scenario::new()
            .battlefield(P0, &[ILLUSIONARY_PRESENCE, ISLAND])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .unknown_library(P0, 9)
            .active_player(P1)
            .step(Step::PostcombatMain)
            .build();
        let mut s = next_upkeep(&s);
        while s.pending.is_some() || !s.stack.is_empty() {
            s = match &s.pending {
                None => resolve_top(&s),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(&s, P0, Some(Payment::tap(&[on(&s, P0, &ISLAND)]))),
                _ => name(&s, P0, land_type),
            };
        }
        let presence = on(&s, P0, &ILLUSIONARY_PRESENCE);
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[presence], P1));
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let blocks = try_declare_blocks(&s, P1, &[(bears, presence)]);
        assert_eq!(blocks.is_ok(), blocked, "{land_type}");
    }
}

/// Illusions of Grandeur: the player who controls it as it leaves loses 20.
#[test]
fn illusions_of_grandeur_costs_whoever_holds_it_last() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSIONS_OF_GRANDEUR, HARMLESS_OFFERING, DISENCHANT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = &ILLUSIONS_OF_GRANDEUR;
    let s = resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 40);
    let illusions = on(&s, P0, card);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .add_to(&give_away(&s, P0, illusions));
    let at = vec![Target::Object(illusions)];
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, at, Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (40, 0));
}

/// Mistfolk counters only a spell that targets it.
#[test]
fn mistfolk_slips_spells_aimed_at_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFOLK, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mistfolk = on(&s, P0, &MISTFOLK);
    for (target, works) in [(mistfolk, true), (on(&s, P0, &GRIZZLY_BEARS), false)] {
        let red = Payment::from_pool().with_pool(vec![0]);
        let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(target)], red);
        let bolt = spell_at(&s, 0);
        let countered = activated(&s, P0, mistfolk, "Counter", &[bolt], vec![]);
        assert_eq!(countered.is_ok(), works);
        if let Ok(s) = countered {
            let s = resolve_top(&s);
            assert!(s.stack.is_empty());
            assert_eq!(s.object(mistfolk).unwrap().damage, 0);
        }
    }
}

/// Mystic Might: only on your own land, which can then pump a creature.
#[test]
fn mystic_might_makes_a_land_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[MYSTIC_MIGHT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let on_land = |land| {
        let at = vec![Target::Object(land)];
        try_cast(&s, P0, &MYSTIC_MIGHT, at, Payment::from_pool())
    };
    assert!(on_land(on(&s, P1, &FOREST)).is_err());
    let s = resolve_top(&on_land(on(&s, P0, &ISLAND)).unwrap());
    let (island, bears) = (on(&s, P0, &ISLAND), on(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&activated(&s, P0, island, "+2/+2", &[bears], vec![]).unwrap());
    assert_eq!(size(&s, bears), (4, 4));
}

/// Mystic Remora: an opponent's noncreature spell, unless they pay {4}.
#[test]
fn mystic_remora_draws_unless_the_opponent_pays() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MYSTIC_REMORA])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .unknown_library(P0, 3)
        .build();
    let green = Payment::from_pool().with_pool(vec![1, 2]);
    let creature = cast(&s, P1, &GRIZZLY_BEARS, vec![], green);
    assert_eq!(creature.stack.len(), 1);
    let red = Payment::from_pool().with_pool(vec![0]);
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)], red);
    let s = resolve_top(&s);
    let lands = Payment::tap(&s.find_all_on_battlefield(P1, &MOUNTAIN));
    let paid = pay(&s, P1, Some(lands));
    assert!(paid.pending.is_none() && paid.player(P0).hand.is_empty());
    let s = option(&pay(&s, P1, None), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Phantasmal Mount and its rider: when either leaves this turn, the other
/// is sacrificed.
#[test]
fn phantasmal_mount_and_rider_fall_together() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTASMAL_MOUNT, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TERROR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mount = on(&s, P0, &PHANTASMAL_MOUNT);
    let ride = |card: &OracleId| {
        activated(
            &s,
            P0,
            mount,
            "Target creature",
            &[on(&s, P0, card)],
            vec![],
        )
    };
    assert!(ride(&HILL_GIANT).is_err());
    let s = resolve_top(&ride(&GRIZZLY_BEARS).unwrap());
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(size(&s, bears), (3, 3));
    for (killed, left) in [(mount, bears), (bears, mount)] {
        let at = vec![Target::Object(killed)];
        let s = resolve_top(&cast(&s, P0, &TERROR, at, Payment::from_pool()));
        assert!(s.object(killed).is_none() && s.object(left).is_some());
        assert!(resolve_top(&s).object(left).is_none());
    }
}

/// Polar Kraken enters tapped and eats a land for each age counter.
#[test]
fn polar_kraken_eats_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[POLAR_KRAKEN, ISLAND, ISLAND, ISLAND])
        .counters(P0, &POLAR_KRAKEN, CounterKind::age(), 1)
        .unknown_library(P0, 9)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&next_upkeep(&s));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: islands[..2].to_vec(),
        },
    );
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
    on(&s, P0, &POLAR_KRAKEN);
}

/// Reality Twist: what each basic land type makes changes; an Island's
/// doesn't, and a dual gives the choice of its two.
#[test]
fn reality_twist_swaps_the_colors_of_land_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[REALITY_TWIST])
        .battlefield(P0, &[PLAINS, SWAMP, MOUNTAIN, FOREST, ISLAND, SAVANNAH])
        .build();
    let made = |card: &OracleId, choice: Option<ManaType>| {
        let land = on(&s, P0, card);
        let s = match choice {
            None => activate(&s, P0, land, 0, vec![], Payment::default()),
            Some(mana) => activate_for_mana(&s, P0, land, 0, Payment::default(), mana),
        };
        let pool = s.unwrap().player(P0).mana_pool.clone();
        assert_eq!(pool.total(), 1);
        ManaType::ALL
            .into_iter()
            .find(|m| pool.get(*m) == 1)
            .unwrap()
    };
    assert_eq!(made(&PLAINS, None), ManaType::Red);
    assert_eq!(made(&SWAMP, None), ManaType::Green);
    assert_eq!(made(&MOUNTAIN, None), ManaType::White);
    assert_eq!(made(&FOREST, None), ManaType::Black);
    assert_eq!(made(&ISLAND, None), ManaType::Blue);
}

/// Snow Devil: flying always, first strike while it blocks and you control
/// a snow land.
#[test]
fn snow_devil_strikes_first_when_blocking_over_snow() {
    for (land, first) in [(SNOW_COVERED_ISLAND, true), (ISLAND, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .attached(P1, &SNOW_DEVIL, P1, &GRIZZLY_BEARS)
            .step(Step::DeclareAttackers)
            .build();
        let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
        assert!(s.has_keyword(bears, Keyword::Flying));
        assert!(!s.has_keyword(bears, Keyword::FirstStrike));
        let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
        let s = block(&s, P1, bears, giant);
        assert_eq!(s.has_keyword(bears, Keyword::FirstStrike), first);
    }
}

/// Soldevi Machinist's mana pays for abilities of artifacts, not for
/// artifact spells or other abilities.
#[test]
fn soldevi_machinist_pays_for_artifact_abilities_only() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SOLDEVI_MACHINIST, ICY_MANIPULATOR, HALLOWED_GROUND, PLAINS],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER, SOL_RING, RAUGRIN_CRYSTAL])
        .build();
    let machinist = on(&s, P0, &SOLDEVI_MACHINIST);
    let s = activate(&s, P0, machinist, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
    let crystal = s.find_in_hand(P0, &RAUGRIN_CRYSTAL).unwrap();
    let cycling = ability_index(&s, crystal, "ycling");
    assert!(
        activate(&s, P0, crystal, cycling, vec![], Payment::from_pool()).is_err(),
        "an artifact card in hand isn't an artifact"
    );
    let icy = on(&s, P0, &ICY_MANIPULATOR);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(activated(&s, P0, icy, "Tap target", &[bears], vec![]).is_ok());
}

/// Word of Undoing: the creature and the white Auras you own on it, not
/// other Auras.
#[test]
fn word_of_undoing_takes_your_white_auras_along() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BLACK_SCARAB, P1, &GRIZZLY_BEARS)
        .attached(P0, &ESSENCE_FLARE, P1, &GRIZZLY_BEARS)
        .attached(P1, &RED_SCARAB, P1, &GRIZZLY_BEARS)
        .hand(P0, &[WORD_OF_UNDOING])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let at = vec![Target::Object(on(&s, P1, &GRIZZLY_BEARS))];
    let s = resolve_top(&cast(&s, P0, &WORD_OF_UNDOING, at, Payment::from_pool()));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &BLACK_SCARAB).is_some());
    assert!(s.find_in_graveyard(P0, &ESSENCE_FLARE).is_some());
    assert!(s.find_in_graveyard(P1, &RED_SCARAB).is_some());
}

/// Shyft: one or more colors, never colorless, for good.
#[test]
fn shyft_becomes_the_colors_you_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[SHYFT])
        .unknown_library(P0, 9)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let s = option(&resolve_top(&next_upkeep(&s)), P0, 1);
    // One bit for each color, in the order of `Color::ALL`.
    let colors = |option| {
        let choice = GameAction::ChooseOption { player: P0, option };
        apply(&s, choice, &ApplyFlags::NONE)
    };
    assert!(colors(0).is_err());
    let s = colors(8 + 16).unwrap();
    let shyft = s
        .characteristics(on(&s, P0, &SHYFT))
        .unwrap()
        .colors
        .clone();
    assert_eq!(shyft, [Color::Red, Color::Green]);
}
