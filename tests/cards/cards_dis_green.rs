//! Behaviour tests for the green Dissension (DIS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Street Savvy: "Enchanted creature gets +0/+2 and can block creatures
/// with landwalk abilities as though they didn't have those abilities"
/// (rule 702.14c): it blocks a swampwalker and a nonbasic-landwalker; an
/// unenchanted creature can't.
#[test]
fn street_savvy_blocks_creatures_with_landwalk() {
    for walker in [BOG_WRAITH, DRYAD_SOPHISTICATE] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&walker))
            .battlefield(P1, &[GRIZZLY_BEARS, SWAMP, TROPICAL_ISLAND])
            .attached(P1, &STREET_SAVVY, P1, &GRIZZLY_BEARS)
            .battlefield(P1, &[GIANT_SPIDER])
            .build();
        let attacker = s.find_on_battlefield(P0, &walker).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
        assert_eq!(s.toughness(bears), Some(4));
        let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
        assert!(try_declare_blocks(&s, P1, &[(spider, attacker)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(bears, attacker)]).is_ok());
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Simic Initiate: "Graft 1": it enters with a +1/+1 counter; when another
/// creature enters (an opponent's too), it may move the counter onto it.
#[test]
fn simic_initiate_grafts_its_counter_onto_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[SIMIC_INITIATE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SIMIC_INITIATE, vec![], Payment::from_pool()));
    let initiate = s.find_on_battlefield(P0, &SIMIC_INITIATE).unwrap();
    assert_eq!(plus_counters(&s, initiate), 1);
    assert_eq!(s.power(initiate), Some(1));
    // P1 casts Grizzly Bears on their own turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIMIC_INITIATE])
        .counters(P0, &SIMIC_INITIATE, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let initiate = s.find_on_battlefield(P0, &SIMIC_INITIATE).unwrap();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 1);
    // The 0/0 with no counter left dies (rule 704.5f).
    let s = act(&s, GameAction::pass(P1));
    assert!(s.object(initiate).is_none());
    assert!(s.find_on_battlefield(P0, &SIMIC_INITIATE).is_none());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a trigger's targets are `targets`, a "may" is
/// accepted, a mana payment taps `P0`'s untapped lands.
fn resolve(s: &GameState, targets: &[Target]) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Aquastrand Spider: "Graft 2" and "{G}: Target creature with a +1/+1
/// counter on it gains reach until end of turn."
#[test]
fn aquastrand_spider_gives_reach_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[AQUASTRAND_SPIDER, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &AQUASTRAND_SPIDER, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let spider = bf(&s, P0, &AQUASTRAND_SPIDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, spider, "reach");
    assert!(
        activate(
            &s,
            P0,
            spider,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "no +1/+1 counter on it"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spider,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(giant, Keyword::Reach));
    assert_eq!(s.power(spider), Some(2));
}

/// Cytoplast Root-Kin: "When this creature enters, put a +1/+1 counter on
/// each other creature you control with a +1/+1 counter on it." and "{2}:
/// Move a +1/+1 counter from target creature you control onto this
/// creature."
#[test]
fn cytoplast_root_kin_spreads_and_moves_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[CYTOPLAST_ROOT_KIN])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYTOPLAST_ROOT_KIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    let root = bf(&s, P0, &CYTOPLAST_ROOT_KIN);
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(plus_counters(&s, giant), 0);
    assert_eq!(plus_counters(&s, elves), 1, "only your creatures");
    assert_eq!(plus_counters(&s, root), 4);
    let i = ability_index(&s, root, "Move a +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            root,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, root), 5);
}

/// Cytospawn Shambler: "{G}: Target creature with a +1/+1 counter on it
/// gains trample until end of turn."
#[test]
fn cytospawn_shambler_gives_trample_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CYTOSPAWN_SHAMBLER, GRIZZLY_BEARS])
        .counters(P0, &CYTOSPAWN_SHAMBLER, CounterKind::PlusOnePlusOne, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let shambler = bf(&s, P0, &CYTOSPAWN_SHAMBLER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, shambler, "trample");
    assert!(
        activate(
            &s,
            P0,
            shambler,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shambler,
            i,
            vec![Target::Object(shambler)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(shambler, Keyword::Trample));
    assert_eq!(s.power(shambler), Some(6));
}

/// Fertile Imagination: "Choose a card type. Target opponent reveals their
/// hand. Create two 1/1 green Saproling creature tokens for each card of the
/// chosen type revealed this way."
#[test]
fn fertile_imagination_makes_two_saprolings_per_chosen_card() {
    for (kind, saprolings) in [(2usize, 4usize), (6, 2), (0, 0)] {
        let s = Scenario::new()
            .hand(P0, &[FERTILE_IMAGINATION])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = cast(
            &s,
            P0,
            &FERTILE_IMAGINATION,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        // Index into `CardType::ALL`: 0 artifact, 2 creature, 6 land.
        let s = option(&s, P0, kind);
        let s = resolve(&s, &[]);
        assert_eq!(count_named(&s, P0, "Saproling Token"), saprolings);
        assert_eq!(s.player(P1).hand.len(), 3, "revealed, not discarded");
    }
}

/// Flash Foliage: "Cast this spell only during combat after blockers are
/// declared. Create a 1/1 green Saproling creature token that's blocking
/// target creature attacking you. Draw a card."
#[test]
fn flash_foliage_blocks_an_attacker_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FLASH_FOLIAGE])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &FLASH_FOLIAGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not during combat"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
    let s = act(&s, GameAction::pass(P1));
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLASH_FOLIAGE,
        vec![Target::Object(bears)],
        Payment::tap(&forests),
    ));
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Saproling Token")
        .expect("a Saproling")
        .id;
    assert!(s.object(token).unwrap().blocking.contains(&bears));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Indrik Stomphowler: "When this creature enters, destroy target artifact
/// or enchantment."
#[test]
fn indrik_stomphowler_destroys_an_artifact_or_enchantment() {
    for victim in [SEAL_OF_FIRE, GOLDEN_EGG] {
        let s = Scenario::new()
            .battlefield(P1, &[victim.clone(), GRIZZLY_BEARS])
            .hand(P0, &[INDRIK_STOMPHOWLER])
            .mana(P0, ManaType::Green, 5)
            .build();
        let target = bf(&s, P1, &victim);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &INDRIK_STOMPHOWLER,
            vec![],
            Payment::from_pool(),
        ));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature is no legal target"
        );
        let s = resolve(&s, &[Target::Object(target)]);
        assert!(s.find_in_graveyard(P1, &victim).is_some());
    }
}

/// Might of the Nephilim: "Target creature gets +2/+2 until end of turn for
/// each of its colors."
#[test]
fn might_of_the_nephilim_scales_with_colors() {
    for (creature, bonus) in [
        (GRIZZLY_BEARS, 2),
        (AZORIUS_FIRST_WING, 4),
        (SERRA_ANGEL, 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .hand(P0, &[MIGHT_OF_THE_NEPHILIM])
            .mana(P0, ManaType::Green, 2)
            .build();
        let c = bf(&s, P0, &creature);
        let base = s.power(c).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MIGHT_OF_THE_NEPHILIM,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(c), Some(base + bonus));
    }
}

/// Patagia Viper: "When this creature enters, create two 1/1 green and blue
/// Snake creature tokens." and "sacrifice it unless {U} was spent to cast it."
#[test]
fn patagia_viper_makes_snakes_and_needs_blue() {
    for (blue, stays) in [(true, true), (false, false)] {
        let mut s = Scenario::new().hand(P0, &[PATAGIA_VIPER]);
        s = if blue {
            s.mana(P0, ManaType::Blue, 1).mana(P0, ManaType::Green, 3)
        } else {
            s.mana(P0, ManaType::Green, 4)
        };
        let s = s.build();
        let s = resolve_top(&cast(&s, P0, &PATAGIA_VIPER, vec![], Payment::from_pool()));
        let s = resolve(&s, &[]);
        assert_eq!(count_named(&s, P0, "Snake Token"), 2);
        assert_eq!(s.find_on_battlefield(P0, &PATAGIA_VIPER).is_some(), stays);
    }
}

/// Protean Hulk: "When this creature dies, search your library for any number
/// of creature cards with total mana value 6 or less, put them onto the
/// battlefield, then shuffle."
#[test]
fn protean_hulk_fetches_creatures_up_to_six_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTEAN_HULK])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES, FOREST])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hulk = bf(&s, P0, &PROTEAN_HULK);
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(hulk)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&bolt(&s));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "only creature cards");
    let all = candidates.clone();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: all
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "total mana value 7 is too much"
    );
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![giant, bears]);
    let s = resolve(&s, &[]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
}

/// Simic Basilisk: "{1}{G}: Until end of turn, target creature with a +1/+1
/// counter on it gains 'Whenever this creature deals combat damage to a
/// creature, destroy that creature at end of combat.'"
#[test]
fn simic_basilisk_grants_a_destroy_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_BASILISK])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &SIMIC_BASILISK, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let basilisk = bf(&s, P0, &SIMIC_BASILISK);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, basilisk, "destroy that creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            basilisk,
            i,
            vec![Target::Object(basilisk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[basilisk], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: basilisk,
            }],
        )
        .build(),
    );
    // 3 damage doesn't kill the 4/4; the granted trigger destroys it at end
    // of combat (the Basilisk itself dies to the Angel's 4 damage).
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Simic Ragworm: "{U}: Untap this creature."
#[test]
fn simic_ragworm_untaps_for_blue() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIMIC_RAGWORM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let worm = bf(&s, P0, &SIMIC_RAGWORM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[worm], P1);
    assert!(s.object(worm).unwrap().tapped);
    let i = ability_index(&s, worm, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, worm, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(worm).unwrap().tapped);
}

/// Sporeback Troll: "{1}{G}: Regenerate target creature with a +1/+1
/// counter on it."
#[test]
fn sporeback_troll_regenerates_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SPOREBACK_TROLL, GRIZZLY_BEARS])
        .counters(P0, &SPOREBACK_TROLL, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let troll = bf(&s, P0, &SPOREBACK_TROLL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, troll, "Regenerate");
    assert!(
        activate(
            &s,
            P0,
            troll,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            troll,
            i,
            vec![Target::Object(troll)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    ));
    let o = s.object(troll).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

/// Sprouting Phytohydra: "Defender. Whenever this creature is dealt damage,
/// you may create a token that's a copy of this creature." It triggers even
/// when the damage kills it.
#[test]
fn sprouting_phytohydra_copies_itself_when_dealt_damage() {
    for (card, damage_kills) in [(SHOCK, true), (LIGHTNING_BOLT, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SPROUTING_PHYTOHYDRA])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Red, 1)
            .build();
        let hydra = bf(&s, P0, &SPROUTING_PHYTOHYDRA);
        let s = resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![Target::Object(hydra)],
            Payment::from_pool(),
        ));
        let s = resolve(&s, &[]);
        assert_eq!(
            s.find_in_graveyard(P0, &SPROUTING_PHYTOHYDRA).is_some(),
            damage_kills
        );
        assert_eq!(
            count_named(&s, P0, "Sprouting Phytohydra"),
            1,
            "the token copy"
        );
    }
}

/// Stomp and Howl: "Destroy target artifact and target enchantment." Both
/// targets are required.
#[test]
fn stomp_and_howl_needs_both_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[GOLDEN_EGG, SEAL_OF_FIRE])
        .hand(P0, &[STOMP_AND_HOWL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let signet = bf(&s, P1, &GOLDEN_EGG);
    let seal = bf(&s, P1, &SEAL_OF_FIRE);
    assert!(
        try_cast(
            &s,
            P0,
            &STOMP_AND_HOWL,
            vec![Target::Object(signet)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOMP_AND_HOWL,
        vec![Target::Object(signet), Target::Object(seal)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GOLDEN_EGG).is_some());
    assert!(s.find_in_graveyard(P1, &SEAL_OF_FIRE).is_some());
}

/// Thrive: "Put a +1/+1 counter on each of X target creatures."
#[test]
fn thrive_puts_a_counter_on_each_of_x_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[THRIVE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &THRIVE,
        vec![
            Target::Object(bears),
            Target::Object(giant),
            Target::Object(elves),
        ],
        3,
        Payment::from_pool(),
    ));
    for c in [bears, giant, elves] {
        assert_eq!(plus_counters(&s, c), 1);
    }
}

/// Utopia Sprawl: "Enchant Forest. As this Aura enters, choose a color.
/// Whenever enchanted Forest is tapped for mana, its controller adds an
/// additional one mana of the chosen color."
#[test]
fn utopia_sprawl_enchants_only_forests_and_adds_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS])
        .hand(P0, &[UTOPIA_SPRAWL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let plains = bf(&s, P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &UTOPIA_SPRAWL,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UTOPIA_SPRAWL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 3); // Red, in `Color::ALL` order
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::Red), 1);
}

/// Verdant Eidolon: "{G}, Sacrifice this creature: Add three mana of any one
/// color. Whenever you cast a multicolored spell, you may return this card
/// from your graveyard to your hand."
#[test]
fn verdant_eidolon_sacrifices_for_mana_and_returns_for_multicolored_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDANT_EIDOLON])
        .mana(P0, ManaType::Green, 1)
        .build();
    let eidolon = bf(&s, P0, &VERDANT_EIDOLON);
    let s = activate_for_mana(&s, P0, eidolon, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
    assert!(s.find_in_graveyard(P0, &VERDANT_EIDOLON).is_some());

    for (spell, returns) in [(AZORIUS_FIRST_WING, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .graveyard(P0, &[VERDANT_EIDOLON])
            .hand(P0, std::slice::from_ref(&spell))
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &spell, vec![], Payment::from_pool());
        let s = resolve(&s, &[]);
        assert_eq!(s.find_in_hand(P0, &VERDANT_EIDOLON).is_some(), returns);
    }
}
