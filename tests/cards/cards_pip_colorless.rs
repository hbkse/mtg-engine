//! Behaviour tests for the colorless Fallout Commander (PIP) cards and
//! lands: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).map_or(0, |o| o.counter(kind))
}

fn named(kind: &str) -> CounterKind {
    CounterKind::Named(kind.into())
}

fn rad(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::rad())
}

/// Activates the ability of `card` that `fragment` names, paying from the
/// pool.
fn use_ability(
    s: &GameState,
    p: PlayerId,
    card: &OracleId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = bf(s, p, card);
    let i = ability_index(s, id, fragment);
    activate(s, p, id, i, targets, Payment::from_pool())
}

/// Three Bobbleheads for P0 (`card` first), with mana.
fn bobbleheads(card: OracleId) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[card, INTELLIGENCE_BOBBLEHEAD, STRENGTH_BOBBLEHEAD])
        .mana(P0, ManaType::Colorless, 5)
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

/// Agility Bobblehead: up to X targets, X counted as it's activated; they
/// gain haste, and only creatures with haste can block them.
#[test]
fn agility_bobblehead_makes_creatures_hasty_and_hard_to_block() {
    let hasty = CardDefinition::creature(OracleId::new("test-hasty"), "Hasty", "{R}", &[], 1, 1)
        .with_keywords(&[Keyword::Haste]);
    let s = Scenario::new()
        .battlefield(P0, &[AGILITY_BOBBLEHEAD, STRENGTH_BOBBLEHEAD])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, hasty)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (bears, giant, angel) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &SERRA_ANGEL),
    );
    let use_on = |ids: &[ObjectId]| {
        use_ability(
            &s,
            P0,
            &AGILITY_BOBBLEHEAD,
            "Up to X",
            ids.iter().map(|id| Target::Object(*id)).collect(),
        )
    };
    assert!(use_on(&[bears, giant, angel]).is_err(), "two Bobbleheads");
    assert!(use_on(&[bf(&s, P1, &GRIZZLY_BEARS)]).is_err(), "not yours");
    assert!(use_on(&[]).is_ok(), "up to");
    let s = resolve_top(&use_on(&[bears, giant]).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste) && s.has_keyword(giant, Keyword::Haste));
    assert!(!s.has_keyword(angel, Keyword::Haste));
    let s = to_declare_blockers(&attack_with(&s, &[bears, giant]));
    let their_bears = bf(&s, P1, &GRIZZLY_BEARS);
    let hasty = s.find_on_battlefield_named(P1, "Hasty").unwrap();
    assert!(try_declare_blocks(&s, P1, &[(their_bears, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(hasty, bears)]).is_ok());
}

/// Endurance Bobblehead: +1/+0 and indestructible for up to X targets; a
/// sorcery-speed ability.
#[test]
fn endurance_bobblehead_protects_up_to_x_creatures() {
    let build = |step| {
        bobbleheads(ENDURANCE_BOBBLEHEAD)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .step(step)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let s = resolve_top(&use_ability(&s, P0, &ENDURANCE_BOBBLEHEAD, "Up to X", both).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.has_keyword(giant, Keyword::Indestructible));
    let upkeep = build(Step::Upkeep);
    assert!(use_ability(&upkeep, P0, &ENDURANCE_BOBBLEHEAD, "Up to X", vec![]).is_err());
}

/// The Bobbleheads whose X is counted as the ability resolves: Charisma
/// (Soldiers), Intelligence (cards) and Strength (counters). With one
/// destroyed in response, X is one less. Each taps for any color.
#[test]
fn bobbleheads_count_as_their_ability_resolves() {
    let hand = |sc: Scenario| {
        sc.hand(P0, &[SHATTER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .unknown_library(P0, 5)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build()
    };
    let respond = |s: &GameState| {
        let last = Target::Object(bf(s, P0, &LUCKY));
        resolve_stack(&cast(s, P0, &SHATTER, vec![last], Payment::from_pool()))
    };
    // The third Bobblehead, the one destroyed.
    const LUCKY: OracleId = ENDURANCE_BOBBLEHEAD;
    let with = |card: OracleId| {
        hand(
            Scenario::new()
                .battlefield(P0, &[card, AGILITY_BOBBLEHEAD, LUCKY])
                .mana(P0, ManaType::Colorless, 5),
        )
    };
    let s = with(CHARISMA_BOBBLEHEAD);
    let used = use_ability(&s, P0, &CHARISMA_BOBBLEHEAD, "Soldier", vec![]).unwrap();
    assert_eq!(count_named(&resolve_top(&used), P0, "Soldier Token"), 3);
    assert_eq!(count_named(&respond(&used), P0, "Soldier Token"), 2);

    let s = with(INTELLIGENCE_BOBBLEHEAD);
    let used = use_ability(&s, P0, &INTELLIGENCE_BOBBLEHEAD, "Draw X", vec![]).unwrap();
    assert_eq!(resolve_top(&used).player(P0).hand.len(), 1 + 3);
    assert_eq!(respond(&used).player(P0).hand.len(), 2);

    let s = with(STRENGTH_BOBBLEHEAD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let used = use_ability(
        &s,
        P0,
        &STRENGTH_BOBBLEHEAD,
        "Put X",
        vec![Target::Object(bears)],
    )
    .unwrap();
    assert_eq!(resolve_top(&used).power(bears), Some(5));
    assert_eq!(respond(&used).power(bears), Some(4));

    for card in [
        CHARISMA_BOBBLEHEAD,
        INTELLIGENCE_BOBBLEHEAD,
        STRENGTH_BOBBLEHEAD,
        AGILITY_BOBBLEHEAD,
        ENDURANCE_BOBBLEHEAD,
        LUCK_BOBBLEHEAD,
        PERCEPTION_BOBBLEHEAD,
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = bf(&s, P0, &card);
        let s = activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Blue).unwrap();
        assert_eq!(s.player(P0).mana_pool.total(), 1);
    }
}

/// Perception Bobblehead looks at X cards; a spell of mana value 3 or less
/// among them may be cast free, the rest go to the bottom.
#[test]
fn perception_bobblehead_casts_a_cheap_spell_it_sees() {
    let s = Scenario::new()
        .battlefield(P0, &[PERCEPTION_BOBBLEHEAD, STRENGTH_BOBBLEHEAD])
        .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &PERCEPTION_BOBBLEHEAD, "Look at", vec![]).unwrap());
    let library = s.player(P0).library.to_vec();
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, library[0], vec![], free()).is_err(),
        "the Angel's mana value is 5"
    );
    let shock = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, library[2], shock, free()).is_err(),
        "only two cards are looked at"
    );
    let done = cast_from(&s, P0, library[1], vec![], free()).unwrap();
    let names = |s: &GameState| -> Vec<String> {
        s.player(P0)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    assert_eq!(names(&done), ["Shock", "Forest", "Serra Angel"]);
    let done = resolve_top(&done);
    bf(&done, P0, &GRIZZLY_BEARS);
    let declined = option(&s, P0, 0);
    assert_eq!(names(&declined)[..2], ["Shock", "Forest"]);
    assert_eq!(declined.player(P0).library.len(), 4);
}

/// Behemoth of Vault 0: four energy as it enters; as it dies, {E} equal to
/// the target's mana value may be paid, and only then a second ability
/// destroys it.
#[test]
fn behemoth_of_vault_0_destroys_what_it_can_pay_for() {
    let (s, _) = cast_creature(&BEHEMOTH_OF_VAULT_0, "{6}");
    assert_eq!(s.player(P0).energy(), 4);

    let mut s = Scenario::new()
        .battlefield(P0, &[BEHEMOTH_OF_VAULT_0])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, FOREST])
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P0).set_counter(CounterKind::energy(), 4);
    let behemoth = Target::Object(bf(&s, P0, &BEHEMOTH_OF_VAULT_0));
    let s = resolve_top(&cast(&s, P0, &MURDER, vec![behemoth], Payment::from_pool()));
    let target = |s: &GameState, p, card: &OracleId| {
        let t = vec![Target::Object(bf(s, p, card))];
        resolve_top(&choose_targets(s, P0, t))
    };
    let forest = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &FOREST))],
    };
    assert!(
        apply(&s, forest, &ApplyFlags::NONE).is_err(),
        "nonland permanent"
    );
    let asked = target(&s, P1, &HILL_GIANT);
    let paid = option(&asked, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert_eq!(paid.stack.len(), 1, "a reflexive trigger");
    bf(&paid, P1, &HILL_GIANT);
    let paid = resolve_top(&paid);
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let declined = option(&asked, P0, 1);
    assert_eq!(declined.player(P0).energy(), 4);
    assert!(declined.stack.is_empty());
    bf(&declined, P1, &HILL_GIANT);
    // Five {E} can't be paid with four.
    let dear = target(&s, P1, &SERRA_ANGEL);
    let dear = if dear.pending.is_some() {
        option(&dear, P0, 1)
    } else {
        dear
    };
    let dear = resolve_stack(&dear);
    assert_eq!(dear.player(P0).energy(), 4);
    bf(&dear, P1, &SERRA_ANGEL);
    // Zero {E} may be paid for a permanent with mana value 0.
    let free = target(&s, P0, &ORNITHOPTER);
    let free = resolve_stack(&option(&free, P0, 0));
    assert_eq!(free.player(P0).energy(), 4);
    assert!(free.find_on_battlefield(P0, &ORNITHOPTER).is_none());
}

/// Brotherhood Vertibird's power counts your artifacts, itself included,
/// and in every zone.
#[test]
fn brotherhood_vertibird_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[BROTHERHOOD_VERTIBIRD, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[BROTHERHOOD_VERTIBIRD])
        .build();
    let vertibird = bf(&s, P0, &BROTHERHOOD_VERTIBIRD);
    let in_hand = s.find_in_hand(P0, &BROTHERHOOD_VERTIBIRD).unwrap();
    assert_eq!(s.characteristics(in_hand).unwrap().power, Some(2));
    let crew = ability_index(&s, vertibird, "Crew");
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![bf(&s, P0, &GRIZZLY_BEARS)])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, vertibird, crew, vec![], payment).unwrap());
    assert_eq!(
        (s.power(vertibird), s.toughness(vertibird)),
        (Some(2), Some(4))
    );
    assert!(s.has_keyword(vertibird, Keyword::Flying));
}

/// Desolate Mire, Ferrous Lake, Overflowing Basin, Sunscorched Divide and
/// Viridescent Bog: "{1}, {T}: Add" two colors.
#[test]
fn the_filter_lands_turn_one_mana_into_two_colors() {
    use ManaType::*;
    for (land, colors) in [
        (DESOLATE_MIRE, [White, Black]),
        (FERROUS_LAKE, [Blue, Red]),
        (OVERFLOWING_BASIN, [Green, Blue]),
        (SUNSCORCHED_DIVIDE, [Red, White]),
        (VIRIDESCENT_BOG, [Black, Green]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .mana(P0, Colorless, 1)
            .build();
        let id = bf(&s, P0, &land);
        let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
        let pool = &s.player(P0).mana_pool;
        assert_eq!(pool.total(), 2);
        for c in colors {
            assert_eq!(pool.get(c), 1, "{land}");
        }
        let broke = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = bf(&broke, P0, &land);
        assert!(activate(&broke, P0, id, 0, vec![], Payment::from_pool()).is_err());
    }
}

/// Diamond City enters with a shield counter, and moves one to a creature
/// once two creatures entered under your control this turn, even if they
/// have left.
#[test]
fn diamond_city_shares_its_shield_after_two_creatures_entered() {
    let s = Scenario::new()
        .hand(P0, &[DIAMOND_CITY, ORNITHOPTER, ORNITHOPTER, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play_land(&s, P0, &DIAMOND_CITY);
    let city = bf(&s, P0, &DIAMOND_CITY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let shield = CounterKind::shield();
    assert_eq!(counters(&s, city, &shield), 1);
    let shield_bears = |s: &GameState| {
        use_ability(
            s,
            P0,
            &DIAMOND_CITY,
            "Move a shield",
            vec![Target::Object(bears)],
        )
    };
    let drop = |s: &GameState| resolve_top(&cast(s, P0, &ORNITHOPTER, vec![], Payment::default()));
    let s = drop(&s);
    assert!(shield_bears(&s).is_err(), "one creature entered");
    let thopter = vec![Target::Object(bf(&s, P0, &ORNITHOPTER))];
    let s = resolve_top(&cast(&s, P0, &SHOCK, thopter, Payment::from_pool()));
    let s = drop(&s);
    let s = resolve_top(&shield_bears(&s).unwrap());
    assert_eq!(counters(&s, city, &shield), 0);
    assert_eq!(counters(&s, bears, &shield), 1);
}

/// ED-E, Lonesome Eyebot gets a quest counter when more creatures attack
/// than it has counters, and cashes them in for cards.
#[test]
fn ed_e_counts_attackers_against_its_quest_counters() {
    let build = |quest| {
        Scenario::new()
            .battlefield(P0, &[ED_E_LONESOME_EYEBOT, GRIZZLY_BEARS, HILL_GIANT])
            .counters(P0, &ED_E_LONESOME_EYEBOT, named("quest"), quest)
            .unknown_library(P0, 5)
            .build()
    };
    let quest = |s: &GameState| counters(s, bf(s, P0, &ED_E_LONESOME_EYEBOT), &named("quest"));
    let pair = |s: &GameState| [bf(s, P0, &GRIZZLY_BEARS), bf(s, P0, &HILL_GIANT)];
    let s = build(1);
    let s = attack_with(&s, &pair(&s));
    assert_eq!(s.stack.len(), 1);
    assert_eq!(quest(&resolve_top(&s)), 2);
    // Two attackers aren't more than two counters.
    let s = build(2);
    let s = attack_with(&s, &pair(&s));
    assert!(s.stack.is_empty());
    assert_eq!(quest(&s), 2);
    // A card, then one for each counter.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&build(2));
    let s = use_ability(&s, P0, &ED_E_LONESOME_EYEBOT, "Draw a card", vec![]).unwrap();
    assert!(s.find_on_battlefield(P0, &ED_E_LONESOME_EYEBOT).is_none());
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 3);
}

/// ED-E's condition is checked again as the trigger resolves (603.4).
#[test]
fn ed_e_checks_the_attackers_again_on_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[ED_E_LONESOME_EYEBOT, GRIZZLY_BEARS, MOUNTAIN])
        .counters(P0, &ED_E_LONESOME_EYEBOT, named("quest"), 0)
        .hand(P0, &[SHOCK])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack_with(&s, &[bears]);
    assert_eq!(s.stack.len(), 1);
    let land = bf(&s, P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&[land]),
    );
    let s = resolve_stack(&s);
    let eyebot = bf(&s, P0, &ED_E_LONESOME_EYEBOT);
    assert_eq!(counters(&s, eyebot, &named("quest")), 0);
}

/// Expert-Level Safe: matching numbers open it; otherwise it takes another
/// card. Nobody may look at the cards.
#[test]
fn expert_level_safe_opens_when_the_numbers_match() {
    let s = Scenario::new()
        .hand(P0, &[EXPERT_LEVEL_SAFE])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &EXPERT_LEVEL_SAFE, vec![], {
        Payment::from_pool()
    }));
    let safe = exiled_owned_by(&s, P0);
    assert_eq!(safe.len(), 2);
    for id in &safe {
        assert!(s.object(*id).unwrap().face_down);
        assert_ne!(s.view_for(P0).object(*id).unwrap().card.name, "Shock");
    }
    let itself = vec![Target::Player(P0)];
    assert!(use_ability(&s, P0, &EXPERT_LEVEL_SAFE, "secretly", itself).is_err());
    let s = use_ability(
        &s,
        P0,
        &EXPERT_LEVEL_SAFE,
        "secretly",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let choose = |a, b| option(&option(&s, P0, a), P1, b);
    for wrong in [0, 4] {
        let bad = GameAction::ChooseOption {
            player: P0,
            option: wrong,
        };
        assert!(apply(&s, bad, &ApplyFlags::NONE).is_err(), "1, 2, or 3");
    }
    for n in 1..=3 {
        let open = choose(n, n);
        assert!(open.find_on_battlefield(P0, &EXPERT_LEVEL_SAFE).is_none());
        assert_eq!(open.player(P0).hand.len(), 2);
        assert!(open.find_in_hand(P0, &SHOCK).is_some());
        assert!(exiled_owned_by(&open, P0).is_empty());
    }
    for (a, b) in [(1, 2), (3, 1)] {
        let shut = choose(a, b);
        bf(&shut, P0, &EXPERT_LEVEL_SAFE);
        assert_eq!(exiled_owned_by(&shut, P0).len(), 3);
        assert!(shut.player(P0).hand.is_empty());
    }
}

/// Pip-Boy 3000: each mode, on the creature that attacked.
#[test]
fn pip_boy_3000_offers_three_things_as_its_bearer_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[FOREST, ISLAND, SWAMP])
        .attached(P0, &PIP_BOY_3000, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .library(P0, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack_with(&s, &[bears]);
    let perk = resolve_top(&option(&s, P0, 1));
    assert_eq!(perk.power(bears), Some(3));
    let sort = resolve_top(&option(&s, P0, 0));
    let giant = sort.find_in_hand(P0, &HILL_GIANT).unwrap();
    let sort = choose(&sort, P0, vec![giant]);
    assert!(sort.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(sort.find_in_hand(P0, &SHOCK).is_some());
    let map = option(&s, P0, 2);
    let (forest, island) = (bf(&s, P0, &FOREST), bf(&s, P0, &ISLAND));
    let map = resolve_top(&choose_targets(
        &map,
        P0,
        vec![Target::Object(forest), Target::Object(island)],
    ));
    let tapped = |id| map.object(id).unwrap().tapped;
    assert!(!tapped(forest) && !tapped(island) && tapped(bf(&s, P0, &SWAMP)));
}

/// Survivor's Med Kit: each mode once; RadAway takes every rad counter from
/// the target player and sacrifices the kit.
#[test]
fn survivors_med_kit_uses_each_mode_once() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SURVIVORS_MED_KIT])
        .unknown_library(P0, 3)
        .build();
    s.player_mut(P1).set_counter(CounterKind::rad(), 4);
    s.player_mut(P0).set_counter(CounterKind::rad(), 1);
    let kit = bf(&s, P0, &SURVIVORS_MED_KIT);
    let mode = |s: &GameState, mode: usize, targets: Vec<Target>| {
        let mut s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(s);
        s.object_mut(kit).unwrap().tapped = false;
        apply(
            &s,
            GameAction::activate(P0, kit, 0)
                .mode(mode)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&mode(&s, 0, vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(mode(&s, 0, vec![]).is_err(), "chosen before");
    let s = resolve_top(&mode(&s, 1, vec![]).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    let s = resolve_top(&mode(&s, 2, vec![Target::Player(P1)]).unwrap());
    assert_eq!((rad(&s, P0), rad(&s, P1)), (1, 0));
    assert!(s.find_on_battlefield(P0, &SURVIVORS_MED_KIT).is_none());
}

/// Nuka-Cola Vending Machine makes a Food, and a tapped Treasure for each
/// Food you sacrifice, for whatever reason.
#[test]
fn nuka_cola_vending_machine_turns_food_into_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[NUKA_COLA_VENDING_MACHINE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &NUKA_COLA_VENDING_MACHINE, "Create", vec![]).unwrap());
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let eat = ability_index(&s, food, "gain 3 life");
    let s = activate(&s, P0, food, eat, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    assert!(s.object(treasure).unwrap().tapped);
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Silver Shroud Costume: attached as it enters, shroud until end of turn;
/// the creature can't be blocked.
#[test]
fn silver_shroud_costume_hides_its_wearer() {
    let s = Scenario::new()
        .hand(P0, &[SILVER_SHROUD_COSTUME, GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILVER_SHROUD_COSTUME,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let costume = bf(&s, P0, &SILVER_SHROUD_COSTUME);
    assert_eq!(s.object(costume).unwrap().attached_to, Some(bears));
    assert!(s.has_keyword(bears, Keyword::Shroud));
    let growth = vec![Target::Object(bears)];
    let green = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    assert!(try_cast(&green, P0, &GIANT_GROWTH, growth, Payment::from_pool()).is_err());
    let s = to_declare_blockers(&attack_with(&s, &[bears]));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        s.pending.is_none() || try_declare_blocks(&s, P1, &[(giant, bears)]).is_err(),
        "can't be blocked"
    );
}

/// T-45 Power Armor: two energy as it enters; +3/+3 and no untapping, but
/// {E} in your upkeep untaps the creature and gives it a counter.
#[test]
fn power_armor_runs_on_energy() {
    let (s, _) = cast_creature(&T_45_POWER_ARMOR, "{2}");
    assert_eq!(s.player(P0).energy(), 2);

    let mut s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .attached(P0, &T_45_POWER_ARMOR, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    s.player_mut(P0).set_counter(CounterKind::energy(), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = to_upkeep_trigger(&s);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 1);
    assert!(declined.object(bears).unwrap().tapped);
    assert_eq!(declined.player(P0).energy(), 1);
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert!(!paid.object(bears).unwrap().tapped);
    for (i, k) in [Keyword::Menace, Keyword::Trample, Keyword::Lifelink]
        .into_iter()
        .enumerate()
    {
        let s = option(&paid, P0, i);
        assert!(s.has_keyword(bears, k));
        assert_eq!(s.object(bears).unwrap().counters.len(), 1);
    }
}

/// Mariposa Military Base: two rad counters for entering tapped, or neither;
/// its {5} costs {1} less for each of your rad counters.
#[test]
fn mariposa_military_base_may_enter_tapped_for_rad_counters() {
    let s = Scenario::new()
        .hand(P0, &[MARIPOSA_MILITARY_BASE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = play_land(&s, P0, &MARIPOSA_MILITARY_BASE);
    let yes = option(&s, P0, 1);
    let base = bf(&yes, P0, &MARIPOSA_MILITARY_BASE);
    assert!(yes.object(base).unwrap().tapped);
    assert_eq!((rad(&yes, P0), rad(&yes, P1)), (2, 0));
    let no = option(&s, P0, 0);
    assert!(
        !no.object(bf(&no, P0, &MARIPOSA_MILITARY_BASE))
            .unwrap()
            .tapped
    );
    assert_eq!(rad(&no, P0), 0);

    let draws = |n: u32, theirs: u32| {
        let mut s = no.clone();
        s.player_mut(P0).set_counter(CounterKind::rad(), n);
        s.player_mut(P1).set_counter(CounterKind::rad(), theirs);
        use_ability(&s, P0, &MARIPOSA_MILITARY_BASE, "Draw a card", vec![])
    };
    assert!(draws(0, 3).is_err(), "{{5}}, with four mana");
    let g = draws(1, 0).unwrap();
    assert_eq!(g.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&g).player(P0).hand.len(), 1);
    assert_eq!(draws(7, 0).unwrap().player(P0).mana_pool.total(), 4);
}

/// Nuka-Nuke Launcher: +3/+0 and intimidate; once it has attacked, two rad
/// counters for each spell the defending player casts until the end of
/// their next turn, wherever the Launcher is by then.
#[test]
fn nuka_nuke_launcher_irradiates_the_defending_players_spells() {
    let blank = || {
        CardDefinition::instant(OracleId::new("test-blank"), "Blank", "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    let mut b = Scenario::new()
        .turn(3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &NUKA_NUKE_LAUNCHER, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST; 9])
        .library(P1, &[FOREST; 9]);
    for p in [P0, P1] {
        for _ in 0..4 {
            b = b.card_in_hand(p, blank());
        }
    }
    let s = b.build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 2));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    let casts = |s: &GameState, p: PlayerId| {
        let s = if s.priority == Some(p) {
            s.clone()
        } else {
            act(s, GameAction::pass(s.priority.unwrap()))
        };
        let card = s.find_in_hand_named(p, "Blank").unwrap();
        resolve_stack(&cast_from(&s, p, card, vec![], Payment::default()).unwrap())
    };
    let s = attack_with(&s, &[bears]);
    // In response, before it resolves: nothing yet.
    let g = act(&s, GameAction::pass(P0));
    let card = g.find_in_hand_named(P1, "Blank").unwrap();
    let g = cast_from(&g, P1, card, vec![], Payment::default()).unwrap();
    assert_eq!(rad(&resolve_stack(&g), P1), 0);
    let mut s = resolve_top(&s);
    let launcher = bf(&s, P0, &NUKA_NUKE_LAUNCHER);
    s.object_mut(launcher).unwrap().attached_to = None;
    let s = casts(&casts(&s, P0), P1);
    assert_eq!((rad(&s, P0), rad(&s, P1)), (0, 2), "this turn already");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && s.priority == Some(P1)
    });
    assert_eq!(rad(&casts(&s, P1), P1), 4);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority == Some(P0));
    assert_eq!(rad(&casts(&s, P1), P1), 2);
}

/// HELIOS One: energy for mana; then X energy, the target's mana value, with
/// the land sacrificed, only as a sorcery.
#[test]
fn helios_one_destroys_a_permanent_of_that_mana_value() {
    let mut s = Scenario::new()
        .battlefield(P0, &[HELIOS_ONE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let g = use_ability(&s, P0, &HELIOS_ONE, "You get {E}", vec![]).unwrap();
    assert_eq!(resolve_top(&g).player(P0).energy(), 1);
    s.player_mut(P0).set_energy(3);
    let helios = bf(&s, P0, &HELIOS_ONE);
    let index = ability_index(&s, helios, "Destroy target");
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let fire = |s: &GameState, x, target| {
        activate_x(s, P0, helios, index, vec![target], Payment::from_pool(), x)
    };
    assert!(fire(&s, 3, bears).is_err(), "mana value 2");
    assert!(
        fire(&s, 4, giant).is_err(),
        "mana value 4, and three energy"
    );
    let forest = Target::Object(bf(&s, P1, &FOREST));
    assert!(fire(&s, 0, forest).is_err(), "a land");
    let g = fire(&s, 2, bears).unwrap();
    assert_eq!(g.player(P0).energy(), 1);
    assert!(g.find_on_battlefield(P0, &HELIOS_ONE).is_none());
    let g = resolve_top(&g);
    assert!(g.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let mut combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[HELIOS_ONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    combat.player_mut(P0).set_energy(2);
    let helios = bf(&combat, P0, &HELIOS_ONE);
    let bears = Target::Object(bf(&combat, P1, &GRIZZLY_BEARS));
    let refused = activate_x(
        &combat,
        P0,
        helios,
        index,
        vec![bears],
        Payment::from_pool(),
        2,
    );
    assert!(refused.is_err(), "only as a sorcery");
}

/// Luck Bobblehead rolls a die for each Bobblehead: a tapped Treasure for
/// each even result, and the game won with exactly seven 6s.
#[test]
fn luck_bobblehead_makes_treasures_and_wins_with_exactly_seven_sixes() {
    let seed = |fits: &dyn Fn(&[u64]) -> bool, dice: usize| {
        (0..200_000_000u64)
            .find(|seed| {
                let mut r = mtg_engine::rng::Rng::new(*seed);
                fits(&(0..dice).map(|_| r.below(6) + 1).collect::<Vec<_>>())
            })
            .expect("a seed")
    };
    let sixes = |rolled: &[u64]| rolled.iter().filter(|n| **n == 6).count();
    let with = |bobbleheads: usize, seed: u64| {
        let mut s = Scenario::new()
            .battlefield(P0, &vec![LUCK_BOBBLEHEAD; bobbleheads])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        s.rng = mtg_engine::rng::Rng::new(seed);
        resolve_top(&use_ability(&s, P0, &LUCK_BOBBLEHEAD, "Roll X", vec![]).unwrap())
    };
    let s = with(3, seed(&|r| r == [2, 5, 6], 3));
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| t.tapped));
    assert!(!s.is_finished());
    // Enough dice that seven 6s turn up soon.
    let s = with(24, seed(&|r| sixes(r) == 7, 24));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    let s = with(24, seed(&|r| sixes(r) == 8, 24));
    assert!(!s.is_finished(), "eight 6s aren't exactly seven");
}

/// C.A.M.P. fortifies a land: tapping it for mana puts a counter on a
/// creature you control, and makes a Junk token if the creature is of a color
/// of that mana.
#[test]
fn camp_grows_a_creature_and_makes_junk_for_the_right_color() {
    let s = Scenario::new()
        .battlefield(P0, &[C_A_M_P, FOREST, SWAMP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let tapped = |land: &OracleId| {
        let land = Target::Object(bf(&s, P0, land));
        let s = resolve_top(&use_ability(&s, P0, &C_A_M_P, "Fortify", vec![land]).unwrap());
        // The other land isn't fortified.
        for other in [FOREST, SWAMP] {
            let id = bf(&s, P0, &other);
            if Target::Object(id) != land {
                let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
                assert!(s.stack.is_empty() && s.pending.is_none());
            }
        }
        let Target::Object(id) = land else {
            unreachable!()
        };
        let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
        let s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Object(bears)]),
            None => s,
        };
        let s = resolve_stack(&s);
        assert_eq!(s.power(bears), Some(3));
        count_named(&s, P0, "Junk Token")
    };
    assert_eq!(tapped(&FOREST), 1, "green mana, a green creature");
    assert_eq!(tapped(&SWAMP), 0);
}

/// A {0} instant doing `effect`, for the tests.
fn trick(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
}

/// Has `p` cast `trick` for nothing, and leaves it on the stack.
fn cast_trick(s: &GameState, p: PlayerId, card: CardDefinition, targets: Vec<Target>) -> GameState {
    let name = card.name.clone();
    let s = Scenario::new().card_in_hand(p, card).add_to(s);
    let s = if s.priority == Some(p) {
        s
    } else {
        act(&s, GameAction::pass(s.priority.unwrap()))
    };
    let id = s.find_in_hand_named(p, &name).unwrap();
    cast_from(&s, p, id, targets, Payment::default()).unwrap()
}

/// Behemoth of Vault 0: with the first ability's target illegal nothing can
/// be paid; the second ability has no target, so a creature with hexproof by
/// then is destroyed all the same.
#[test]
fn behemoth_of_vault_0_targets_once() {
    let mut s = Scenario::new()
        .battlefield(P0, &[BEHEMOTH_OF_VAULT_0])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P0).set_counter(CounterKind::energy(), 4);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let behemoth = Target::Object(bf(&s, P0, &BEHEMOTH_OF_VAULT_0));
    let s = resolve_top(&cast(&s, P0, &MURDER, vec![behemoth], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![giant]);
    let hide = |s: &GameState| {
        let hexproof = trick(
            "Hide",
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
        );
        resolve_top(&cast_trick(s, P1, hexproof, vec![giant]))
    };
    let fizzled = resolve_top(&hide(&s));
    assert!(fizzled.pending.is_none() && fizzled.stack.is_empty());
    assert_eq!(fizzled.player(P0).energy(), 4);
    let paid = option(&resolve_top(&s), P0, 0);
    assert_eq!(paid.stack.len(), 1);
    let destroyed = resolve_top(&hide(&paid));
    assert!(destroyed.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Junktown makes three Junk; a Junk exiles the top card, a land as well as
/// a spell, to be played this turn.
#[test]
fn junktown_leaves_three_junk() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNKTOWN])
        .library(P0, &[FOREST, SHOCK, SHOCK])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let town = bf(&s, P0, &JUNKTOWN);
    let tapped = activate(&s, P0, town, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 4);
    assert!(use_ability(&s, P0, &JUNKTOWN, "three Junk", vec![]).is_err());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = use_ability(&s, P0, &JUNKTOWN, "three Junk", vec![]).unwrap();
    assert!(s.find_on_battlefield(P0, &JUNKTOWN).is_none());
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Junk Token"), 3);
    let junk = s.find_on_battlefield_named(P0, "Junk Token").unwrap();
    let i = ability_index(&s, junk, "Exile the top card");
    let s = activate(&s, P0, junk, i, vec![], Payment::default()).unwrap();
    assert_eq!(count_named(&s, P0, "Junk Token"), 2);
    let another = s.find_on_battlefield_named(P0, "Junk Token").unwrap();
    assert!(
        activate(&s, P0, another, i, vec![], Payment::default()).is_err(),
        "only as a sorcery"
    );
    let s = resolve_top(&s);
    let land = GameAction::play_land(P0, exiled(&s, &FOREST)).build();
    bf(&act(&s, land), P0, &FOREST);
    // Only this turn.
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let late = GameAction::play_land(P0, exiled(&next, &FOREST)).build();
    assert!(apply(&next, late, &ApplyFlags::NONE).is_err());
}

/// Mister Gutsy grows for your Aura and Equipment spells only, and leaves a
/// Junk for each +1/+1 counter it died with.
#[test]
fn mister_gutsy_grows_and_leaves_junk() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_GUTSY])
        .hand(P0, &[HOLY_STRENGTH, PIP_BOY_3000, SOL_RING, MURDER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let gutsy = bf(&s, P0, &MISTER_GUTSY);
    let murder = |s: &GameState| {
        resolve_stack(&cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(gutsy)],
            Payment::from_pool(),
        ))
    };
    assert_eq!(count_named(&murder(&s), P0, "Junk Token"), 0);
    let with =
        |s: &GameState, card: &OracleId, targets| cast(s, P0, card, targets, Payment::from_pool());
    let ring = with(&s, &SOL_RING, vec![]);
    assert_eq!(ring.stack.len(), 1, "neither Aura nor Equipment");
    let s = with(&s, &HOLY_STRENGTH, vec![Target::Object(gutsy)]);
    assert_eq!(s.stack.len(), 2, "as it's cast");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, gutsy), (3, 4));
    let s = resolve_stack(&with(&s, &PIP_BOY_3000, vec![]));
    assert_eq!(counters(&s, gutsy, &CounterKind::PlusOnePlusOne), 2);
    let theirs = CardDefinition::instant(OracleId::new("test-theirs"), "Theirs", "{0}")
        .with_subtypes(&["Aura"])
        .spell(vec![], Effect::gain_life(1));
    assert_eq!(cast_trick(&s, P1, theirs, vec![]).stack.len(), 1);
    let s = murder(&s);
    assert_eq!(count_named(&s, P0, "Junk Token"), 2);
}

/// Recon Craft Theta brings an Alien that lives by its +1/+1 counter, and
/// proliferates as it attacks: any of the permanents and players with
/// counters, or none.
#[test]
fn recon_craft_theta_lands_an_alien_and_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[RECON_CRAFT_THETA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RECON_CRAFT_THETA,
        vec![],
        Payment::from_pool(),
    ));
    let alien = s.find_on_battlefield_named(P0, "Alien Token").unwrap();
    assert_eq!(pt(&s, alien), (1, 1));
    assert_eq!(counters(&s, alien, &CounterKind::PlusOnePlusOne), 1);
    let looks = s.characteristics(alien).unwrap();
    assert_eq!(looks.colors, [Color::Blue]);
    assert!(looks.has_subtype("Alien"));

    let mut s = s;
    s.player_mut(P1).set_counter(CounterKind::rad(), 1);
    let craft = bf(&s, P0, &RECON_CRAFT_THETA);
    s.object_mut(craft).unwrap().summoning_sick = false;
    let crew = ability_index(&s, craft, "Crew");
    let by = |id| activate(&s, P0, craft, crew, vec![], tapping(&[id]));
    assert!(by(alien).is_err(), "power 1");
    let s = resolve_top(&by(bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(pt(&s, craft), (4, 4));
    assert!(s.has_keyword(craft, Keyword::Flying));
    let s = resolve_top(&attack_with(&s, &[craft]));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![giant],
    };
    assert!(
        apply(&s, refused, &ApplyFlags::NONE).is_err(),
        "no counter on it"
    );
    let after = |targets| {
        let s = choose_targets(&s, P0, targets);
        let plus = |id| counters(&s, id, &CounterKind::PlusOnePlusOne);
        (plus(alien), plus(angel), rad(&s, P1))
    };
    assert_eq!(after(vec![]), (1, 1, 1));
    assert_eq!(
        after(vec![Target::Object(alien), Target::Player(P1)]),
        (2, 1, 2)
    );
}

/// Perception Bobblehead lets you cast one of the cheap spells it sees, not
/// each of them.
#[test]
fn perception_bobblehead_casts_only_one_spell() {
    let s = bobbleheads(PERCEPTION_BOBBLEHEAD)
        .library(P0, &[GRIZZLY_BEARS, ORNITHOPTER, FOREST, SHOCK])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &PERCEPTION_BOBBLEHEAD, "Look at", vec![]).unwrap());
    let library = s.player(P0).library.to_vec();
    let forest = GameAction::ChooseObjects {
        player: P0,
        objects: vec![library[2]],
    };
    assert!(apply(&s, forest, &ApplyFlags::NONE).is_err(), "a land");
    let s = choose(&s, P0, vec![library[0]]);
    let s = cast_from(&s, P0, library[0], vec![], free()).unwrap();
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let s = resolve_stack(&s);
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    let left = &s.player(P0).library;
    assert_eq!(left.len(), 3);
    assert_eq!(s.object(left[0]).unwrap().card.name, "Shock");
}

/// Pip-Boy 3000: "up to two target lands" are two lands, or one, or none.
#[test]
fn pip_boy_3000_untaps_up_to_two_different_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield_tapped(P1, &[ISLAND])
        .attached(P0, &PIP_BOY_3000, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = option(&attack_with(&s, &[bears]), P0, 2);
    let forest = Target::Object(bf(&s, P0, &FOREST));
    let island = bf(&s, P1, &ISLAND);
    let aim = |targets| {
        let player = P0;
        apply(
            &s,
            GameAction::ChooseTargets { player, targets },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(vec![forest, forest]).is_err(), "two lands");
    assert!(aim(vec![Target::Object(bears)]).is_err(), "a land");
    assert!(aim(vec![]).is_ok());
    let one = resolve_top(&aim(vec![Target::Object(island)]).unwrap());
    assert!(!one.object(island).unwrap().tapped, "anyone's land");
}

/// Diamond City counts creatures that entered under your control, not your
/// opponent's.
#[test]
fn diamond_city_counts_only_your_creatures() {
    let token =
        || CardDefinition::creature(OracleId::new("test-dude"), "Dude", "{0}", &["Human"], 1, 1);
    let makes = |who, n| {
        trick(
            "Muster",
            vec![],
            Effect::create_tokens_for(who, token(), Amount::Fixed(n)),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[DIAMOND_CITY, GRIZZLY_BEARS])
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let shield = |s: &GameState| use_ability(s, P0, &DIAMOND_CITY, "Move a shield", vec![bears]);
    let made = |who, n| resolve_top(&cast_trick(&s, P0, makes(who, n), vec![]));
    assert!(shield(&made(PlayerRef::EachPlayer, 1)).is_err());
    assert!(shield(&made(PlayerRef::EachOpponent, 2)).is_err());
    assert!(shield(&made(PlayerRef::Controller, 2)).is_ok());
}

/// Expert-Level Safe destroyed in response still gives up its cards when the
/// numbers match.
#[test]
fn expert_level_safe_opens_after_it_was_destroyed() {
    let s = Scenario::new()
        .hand(P0, &[EXPERT_LEVEL_SAFE, SHATTER])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &EXPERT_LEVEL_SAFE,
        vec![],
        Payment::from_pool(),
    ));
    let opponent = vec![Target::Player(P1)];
    let s = use_ability(&s, P0, &EXPERT_LEVEL_SAFE, "secretly", opponent).unwrap();
    let safe = vec![Target::Object(bf(&s, P0, &EXPERT_LEVEL_SAFE))];
    let s = resolve_top(&cast(&s, P0, &SHATTER, safe, Payment::from_pool()));
    let s = option(&option(&resolve_top(&s), P0, 2), P1, 2);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Nuka-Cola Vending Machine: any Food you sacrifice, a nontoken one and
/// without its own ability too; not one your opponent sacrifices.
#[test]
fn nuka_cola_vending_machine_sees_any_food_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[NUKA_COLA_VENDING_MACHINE, CANDY_TRAIL])
        .battlefield(P1, &[CANDY_TRAIL])
        .build();
    let diet = |who| {
        trick(
            "Diet",
            vec![],
            Effect::PlayerSacrifices {
                player: who,
                filter: ObjectFilter::permanent().subtype("Food"),
                count: Amount::Fixed(1),
            },
        )
    };
    let theirs = resolve_stack(&cast_trick(&s, P0, diet(PlayerRef::EachOpponent), vec![]));
    assert!(theirs.find_on_battlefield(P1, &CANDY_TRAIL).is_none());
    assert_eq!(count_named(&theirs, P0, "Treasure Token"), 0);
    let both = resolve_stack(&cast_trick(&s, P0, diet(PlayerRef::EachPlayer), vec![]));
    assert_eq!(count_named(&both, P0, "Treasure Token"), 1);
}

/// C.A.M.P. triggers when the land pays for a spell too; mana of two colors
/// makes one Junk when the creature is either color (the ruling), and
/// colorless mana shares no color, even with a colorless creature.
#[test]
fn camp_looks_at_every_color_the_land_produced() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, VIRIDESCENT_BOG, JUNKTOWN])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let fortified = |land: &OracleId| {
        // Fortified already.
        let mut s = Scenario::new().battlefield(P0, &[C_A_M_P]).add_to(&s);
        let camp = bf(&s, P0, &C_A_M_P);
        s.object_mut(camp).unwrap().attached_to = Some(bf(&s, P0, land));
        s
    };
    let junk = |s: &GameState, creature: &OracleId| {
        let id = bf(s, P0, creature);
        let s = resolve_stack(&choose_targets(s, P0, vec![Target::Object(id)]));
        assert_eq!(counters(&s, id, &CounterKind::PlusOnePlusOne), 1);
        count_named(&s, P0, "Junk Token")
    };
    let tap = |s: &GameState, land: &OracleId| {
        activate(s, P0, bf(s, P0, land), 0, vec![], Payment::from_pool()).unwrap()
    };
    let bog = tap(&fortified(&VIRIDESCENT_BOG), &VIRIDESCENT_BOG);
    assert_eq!(junk(&bog, &GRIZZLY_BEARS), 1);
    assert_eq!(junk(&bog, &ORNITHOPTER), 0);
    let town = tap(&fortified(&JUNKTOWN), &JUNKTOWN);
    assert_eq!(junk(&town, &ORNITHOPTER), 0);
    let s = fortified(&FOREST);
    let bears = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    let paid = Payment::tap(&[bf(&s, P0, &FOREST)]);
    let s = cast(&s, P0, &GIANT_GROWTH, bears, paid);
    assert_eq!(junk(&s, &GRIZZLY_BEARS), 1);
}
