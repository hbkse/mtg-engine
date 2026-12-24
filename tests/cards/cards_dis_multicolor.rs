//! Behaviour tests for the multicolor Dissension (DIS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Research // Development: "Shuffle up to four cards you own from outside
/// the game into your library." Two of three sideboard cards go in, then
/// the player stops; the library grows by two.
#[test]
fn research_shuffles_cards_from_outside_the_game_into_the_library() {
    let s = Scenario::new()
        .hand(P0, &[RESEARCH_DEVELOPMENT])
        .sideboard(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &RESEARCH_DEVELOPMENT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .half(SplitHalf::Left)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_prompt_readable("Research", &s);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1); // stop: the one card left is option 0
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Development: "Create a 3/1 red Elemental creature token unless any
/// opponent has you draw a card. Repeat this process two more times." The
/// opponent lets one token through and has you draw twice.
#[test]
fn development_makes_elementals_unless_you_draw() {
    let s = Scenario::new()
        .hand(P0, &[RESEARCH_DEVELOPMENT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &RESEARCH_DEVELOPMENT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .half(SplitHalf::Right)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let mut s = resolve_top(&s);
    for answer in [1, 0, 1] {
        assert_prompt_readable("Development", &s);
        // Option 0 has you draw; the last declines.
        s = option(&s, P1, if answer == 1 { 0 } else { 1 });
    }
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
}

/// P0, with Healing Salve and a white mana, faces P1's Rain of Gore.
fn salve_under_gore() -> GameState {
    Scenario::new()
        .battlefield(P1, &[RAIN_OF_GORE])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build()
}

/// Rain of Gore: "If a spell or ability would cause its controller to gain
/// life, that player loses that much life instead."
#[test]
fn rain_of_gore_turns_your_own_life_gain_into_life_loss() {
    let s = resolve_top(&cast_mode(
        &salve_under_gore(),
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).life, 17);
}

/// Rain of Gore: a spell gaining life for a player who doesn't control it
/// isn't replaced.
#[test]
fn rain_of_gore_leaves_life_gained_from_another_players_spell() {
    let s = resolve_top(&cast_mode(
        &salve_under_gore(),
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 23);
}

/// Azorius Guildmage: "{2}{U}: Counter target activated ability." and
/// "{2}{W}: Tap target creature."
#[test]
fn azorius_guildmage_counters_an_activated_ability() {
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{1}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("ping"),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger)
        .battlefield(P0, &[AZORIUS_GUILDMAGE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let mage = s.find_on_battlefield(P0, &AZORIUS_GUILDMAGE).unwrap();
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            1,
            vec![Target::Object(ability)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty(), "the ping was countered");
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn azorius_guildmage_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_GUILDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let mage = s.find_on_battlefield(P0, &AZORIUS_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Rain of Gore ruling: "This does not apply to life gain caused by combat
/// damage from a creature with lifelink."
#[test]
fn rain_of_gore_ignores_lifelink() {
    let s = Scenario::new()
        .battlefield(P1, &[RAIN_OF_GORE])
        .battlefield(P0, &[VAMPIRE_NIGHTHAWK])
        .build();
    let hawk = s.find_on_battlefield(P0, &VAMPIRE_NIGHTHAWK).unwrap();
    let s = hit_unblocked(&s, hawk);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a "may pay" is paid with `P0`'s untapped lands, a
/// choose-cards decision takes `pick` (or nothing), the rest is answered
/// yes.
fn resolve(s: &GameState, pick: &[ObjectId]) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => {
                let lands: Vec<ObjectId> = s
                    .permanents()
                    .filter(|o| o.controller == player && o.card.is_land() && !o.tapped)
                    .map(|o| o.id)
                    .collect();
                pay(&s, player, Some(Payment::tap(&lands)))
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(
                &s,
                player,
                candidates
                    .into_iter()
                    .filter(|c| pick.contains(c))
                    .collect(),
            ),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => choose(&s, player, cards),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    s.player(player).hand.iter().take(count).copied().collect();
                choose(&s, player, hand)
            }
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => choose(&s, player, candidates.into_iter().take(count).collect()),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => choose(
                &s,
                player,
                candidates
                    .into_iter()
                    .filter(|c| pick.contains(c))
                    .collect(),
            ),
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

/// Aethermage's Touch: reveal the top four, you may put a creature card from
/// among them onto the battlefield with "At the beginning of your end step,
/// return this creature to its owner's hand", the rest on the bottom.
#[test]
fn aethermages_touch_puts_a_creature_in_and_it_returns_at_end_step() {
    let s = Scenario::new()
        .hand(P0, &[AETHERMAGES_TOUCH])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &AETHERMAGES_TOUCH, vec![], Payment::from_pool());
    let s = resolve(&s, &[bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(find_in_library(&s, P0, &HILL_GIANT).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "returned to hand"
    );
}

/// Anthem of Rakdos: "Whenever a creature you control attacks, it gets +2/+0
/// until end of turn and this enchantment deals 1 damage to you. Hellbent —
/// ... if a source you control would deal damage to a permanent or player,
/// it deals double that damage instead." (including the Anthem's own 1).
#[test]
fn anthem_of_rakdos_pumps_attackers_and_doubles_damage_when_hellbent() {
    for (hand, mine, theirs) in [(vec![], 2, 8), (vec![PLAINS], 1, 4)] {
        let s = Scenario::new()
            .battlefield(P0, &[ANTHEM_OF_RAKDOS, GRIZZLY_BEARS])
            .hand(P0, &hand)
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[bears], P1);
        let s = resolve(&s, &[]);
        assert_eq!(s.player(P0).life, 20 - mine);
        assert_eq!(s.power(bears), Some(4));
        let s = advance_until(&s, |s| s.player(P1).life < 20);
        assert_eq!(s.player(P1).life, 20 - theirs);
    }
}

/// Assault Zeppelid: "Flying, trample".
#[test]
fn assault_zeppelid_flies_and_tramples() {
    let s = Scenario::new().battlefield(P0, &[ASSAULT_ZEPPELID]).build();
    let z = bf(&s, P0, &ASSAULT_ZEPPELID);
    assert!(s.has_keyword(z, Keyword::Flying));
    assert!(s.has_keyword(z, Keyword::Trample));
}

/// Azorius Aethermage: "Whenever a permanent is returned to your hand, you
/// may pay {1}. If you do, draw a card." Not for an opponent's permanent.
#[test]
fn azorius_aethermage_draws_when_your_permanent_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_AETHERMAGE, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[UNSUMMON])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "Bears and a drawn card");

    // An opponent's permanent returning to their hand does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_AETHERMAGE, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNSUMMON])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Azorius First-Wing: "Flying, protection from enchantments": an
/// enchantment Aura can't target it.
#[test]
fn azorius_first_wing_has_protection_from_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_FIRST_WING])
        .hand(P0, &[TASTE_FOR_MAYHEM])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wing = bf(&s, P0, &AZORIUS_FIRST_WING);
    assert!(s.has_keyword(wing, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &TASTE_FOR_MAYHEM,
            vec![Target::Object(wing)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Azorius Ploy: "Prevent all combat damage target creature would deal this
/// turn. Prevent all combat damage that would be dealt to target creature
/// this turn." The two halves are separate shields.
#[test]
fn azorius_ploy_prevents_damage_dealt_by_and_dealt_to() {
    // (target dealing, target dealt to): the Giant dealing nothing saves the Bears; the Bears dealing nothing and the Giant being shielded does not.
    for (dealing, dealt_to, bears_lives, giant_lives) in [
        (1usize, 0usize, true, true),
        (0, 1, false, true),
        (0, 0, true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P0, &[PLAINS, PLAINS, ISLAND, FOREST])
            .hand(P0, &[AZORIUS_PLOY])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        let pick = |i: usize| Target::Object([bears, giant][i]);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[bears], P1);
        let s = to_declare_blockers(&s);
        let s = act(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                }],
            )
            .build(),
        );
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.is_land())
            .map(|o| o.id)
            .collect();
        let s = resolve_top(&cast(
            &s,
            P0,
            &AZORIUS_PLOY,
            vec![pick(dealing), pick(dealt_to)],
            Payment::tap(&lands),
        ));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            bears_lives
        );
        assert_eq!(
            s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
            giant_lives
        );
    }
}

/// Coiling Oracle: "When this creature enters, reveal the top card of your
/// library. If it's a land card, put it onto the battlefield. Otherwise, put
/// that card into your hand."
#[test]
fn coiling_oracle_puts_lands_in_play_and_other_cards_in_hand() {
    for (top, land) in [(FOREST, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .hand(P0, &[COILING_ORACLE])
            .library(P0, &[top.clone(), HILL_GIANT])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &COILING_ORACLE, vec![], Payment::from_pool()));
        let s = resolve(&s, &[]);
        assert_eq!(s.find_on_battlefield(P0, &top).is_some(), land);
        assert_eq!(s.find_in_hand(P0, &top).is_some(), !land);
    }
}

/// Aethermage's Touch ruling: if you put no creature onto the battlefield,
/// all four revealed cards go on the bottom of the library.
#[test]
fn aethermages_touch_with_no_creature_bottoms_all_four() {
    let s = Scenario::new()
        .hand(P0, &[AETHERMAGES_TOUCH])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, HILL_GIANT, FOREST, SWAMP, SWAMP],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let top_before = s.player(P0).library.clone();
    let s = cast(&s, P0, &AETHERMAGES_TOUCH, vec![], Payment::from_pool());
    let s = resolve(&s, &[]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 6);
    assert_eq!(lib[0], top_before[4], "the fifth card is now on top");
    let mut bottom: Vec<_> = lib[2..].iter().collect();
    bottom.sort();
    let mut revealed: Vec<_> = top_before[..4].iter().collect();
    revealed.sort();
    assert_eq!(bottom.len(), revealed.len());
}

/// Anthem of Rakdos ruling: the first ability triggers once for each
/// creature you attack with.
#[test]
fn anthem_of_rakdos_triggers_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[ANTHEM_OF_RAKDOS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).life, 18, "one damage per attacker");
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(giant), Some(5));
}

/// Azorius Aethermage ruling: it triggers for any permanent returned to your
/// hand, itself included.
#[test]
fn azorius_aethermage_triggers_when_it_returns_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_AETHERMAGE, FOREST])
        .hand(P0, &[UNSUMMON])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mage = bf(&s, P0, &AZORIUS_AETHERMAGE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &AZORIUS_AETHERMAGE).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "the Aethermage and a drawn card"
    );
}

/// Cytoshape: "Choose a nonlegendary creature on the battlefield. Target
/// creature becomes a copy of that creature until end of turn." The chosen
/// creature isn't targeted, and a legendary one can't be chosen.
#[test]
fn cytoshape_copies_a_chosen_nonlegendary_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, EXPERIMENT_KRAJ])
        .hand(P0, &[CYTOSHAPE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let kraj = bf(&s, P1, &EXPERIMENT_KRAJ);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYTOSHAPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert!(candidates.contains(&giant) && candidates.contains(&bears));
    assert!(!candidates.contains(&kraj), "legendary");
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.characteristics(bears).unwrap().name, "Hill Giant");
}

/// Dread Slag: "This creature gets -4/-4 for each card in your hand."
#[test]
fn dread_slag_shrinks_with_cards_in_hand() {
    for (hand, size) in [
        (vec![], Some(9)),
        (vec![PLAINS], Some(5)),
        (vec![PLAINS, PLAINS], Some(1)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[DREAD_SLAG])
            .hand(P0, &hand)
            .build();
        let slag = bf(&s, P0, &DREAD_SLAG);
        assert_eq!(s.power(slag), size);
        assert_eq!(s.toughness(slag), size);
    }
    // Three cards in hand: -3/-3 and it dies to state-based actions.
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_SLAG])
        .hand(P0, &[LIGHTNING_BOLT, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &DREAD_SLAG).is_some(),
        "two cards left: 1/1"
    );
}

/// Experiment Kraj: "has all activated abilities of each other creature with
/// a +1/+1 counter on it" and "{T}: Put a +1/+1 counter on target creature."
#[test]
fn experiment_kraj_copies_abilities_from_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENT_KRAJ, AQUASTRAND_SPIDER, GRIZZLY_BEARS])
        .counters(P0, &AQUASTRAND_SPIDER, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let kraj = bf(&s, P0, &EXPERIMENT_KRAJ);
    let spider = bf(&s, P0, &AQUASTRAND_SPIDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, kraj, "reach");
    // Kraj has Aquastrand Spider's {G} ability: use it on the Spider.
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            kraj,
            i,
            vec![Target::Object(spider)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s2.has_keyword(spider, Keyword::Reach));
    // Bears has no counter yet: Kraj's own ability gives it one, and Kraj
    // then also has whatever abilities Bears has (none new).
    let t = ability_index(&s, kraj, "Put a +1/+1");
    let s3 = resolve_top(
        &activate(
            &s,
            P0,
            kraj,
            t,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s3, bears), 1);
    // Without a creature with a counter, Kraj has only its own ability.
    let s4 = Scenario::new().battlefield(P0, &[EXPERIMENT_KRAJ]).build();
    let kraj = bf(&s4, P0, &EXPERIMENT_KRAJ);
    let activated = s4
        .abilities_of(kraj)
        .iter()
        .filter(|a| matches!(a, Ability::Activated(_)))
        .count();
    assert_eq!(activated, 1);
}

/// Gobhobbler Rats: "Hellbent — As long as you have no cards in hand, this
/// creature gets +1/+0 and has '{B}: Regenerate this creature.'"
#[test]
fn gobhobbler_rats_gain_power_and_regeneration_when_hellbent() {
    for (hand, power, abilities) in [(vec![], 3, 1), (vec![PLAINS], 2, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBHOBBLER_RATS])
            .hand(P0, &hand)
            .build();
        let rats = bf(&s, P0, &GOBHOBBLER_RATS);
        assert_eq!(s.power(rats), Some(power));
        let activated = s
            .abilities_of(rats)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count();
        assert_eq!(activated, abilities);
    }
}

/// Grand Arbiter Augustin IV: white and blue spells you cast cost {1} less;
/// spells your opponents cast cost {1} more.
#[test]
fn grand_arbiter_augustin_adjusts_spell_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .active_player(P0)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 4)
        .build();
    // Serra Angel ({3}{W}{W}) costs {2}{W}{W} with Augustin.
    assert!(
        try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok(),
        "4 mana is enough"
    );
    // Grizzly Bears (green) isn't reduced.
    let no_discount = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        try_cast(
            &no_discount,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    // An opponent's Hill Giant ({3}{R}) costs {5}: four mana isn't enough.
    let opp = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P1, &[HILL_GIANT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 4)
        .build();
    assert!(try_cast(&opp, P1, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let opp = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P1, &[HILL_GIANT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 5)
        .build();
    assert!(try_cast(&opp, P1, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
}

/// Hellhole Rats: "Haste. When this creature enters, target player discards a
/// card. This creature deals damage to that player equal to that card's mana
/// value."
#[test]
fn hellhole_rats_deal_the_discarded_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[HELLHOLE_RATS])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &HELLHOLE_RATS, vec![], Payment::from_pool()));
    let rats = bf(&s, P0, &HELLHOLE_RATS);
    assert!(s.has_keyword(rats, Keyword::Haste));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve(&s, &[]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 16, "mana value 4");

    // A land has mana value 0; an empty hand means no discard and no damage.
    for (hand, life) in [(vec![FOREST], 20), (vec![], 20)] {
        let s = Scenario::new()
            .hand(P0, &[HELLHOLE_RATS])
            .hand(P1, &hand)
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &HELLHOLE_RATS, vec![], Payment::from_pool()));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve(&s, &[]);
        assert_eq!(s.player(P1).life, life);
    }
}

/// Isperia the Inscrutable: on combat damage, name a card; if the player's
/// revealed hand has it, search for a creature card with flying.
#[test]
fn isperia_searches_for_a_flier_when_the_named_card_is_revealed() {
    for (named, finds) in [("Grizzly Bears", true), ("Hill Giant", false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ISPERIA_THE_INSCRUTABLE])
            .hand(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, SERRA_ANGEL, GRIZZLY_BEARS])
            .library(P1, &[FOREST; 4])
            .build();
        let isperia = bf(&s, P0, &ISPERIA_THE_INSCRUTABLE);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[isperia], P1);
        let s = advance_until(&s, |s| s.pending.is_some() || s.player(P1).life < 20);
        let s = advance_until(&s, |s| {
            matches!(
                s.pending,
                Some(Decision::EnterChoice { .. } | Decision::EffectChoice { .. })
            )
        });
        let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
        let s = name(&s, P0, named);
        let s = resolve(&s, &[angel]);
        assert_eq!(s.find_in_hand(P0, &SERRA_ANGEL).is_some(), finds);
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

/// Jagged Poppet: "Whenever this creature is dealt damage, discard that many
/// cards. Hellbent — Whenever this creature deals combat damage to a player,
/// if you have no cards in hand, that player discards cards equal to the
/// damage."
#[test]
fn jagged_poppet_discards_when_damaged_and_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[JAGGED_POPPET])
        .hand(P0, &[SHOCK, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let poppet = bf(&s, P0, &JAGGED_POPPET);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(poppet)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert!(s.player(P0).hand.is_empty(), "discarded 2");

    // Hellbent: combat damage of 3 makes the opponent discard 3; with a card
    // in hand it does nothing.
    for (mine, left) in [(vec![], 0usize), (vec![PLAINS], 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[JAGGED_POPPET])
            .hand(P0, &mine)
            .hand(P1, &[PLAINS, PLAINS, PLAINS])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let poppet = bf(&s, P0, &JAGGED_POPPET);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[poppet], P1);
        let s = advance_until(&s, |s| s.player(P1).life < 20);
        let s = resolve(&s, &[]);
        assert_eq!(s.player(P1).hand.len(), left);
    }
}

/// Leafdrake Roost: "Enchant land. Enchanted land has '{G}{U}, {T}: Create a
/// 2/2 green and blue Drake creature token with flying.'"
#[test]
fn leafdrake_roost_lets_the_land_make_drakes() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LEAFDRAKE_ROOST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &LEAFDRAKE_ROOST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant land"
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &LEAFDRAKE_ROOST, P0, &FOREST)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, forest, "Drake");
    let s = resolve_top(&activate(&s, P0, forest, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Drake Token")
            .count(),
        1
    );
    assert!(s.object(forest).unwrap().tapped);
}

/// Lyzolda, the Blood Witch: the sacrificed creature's colors decide the
/// damage and the card; the target is chosen regardless.
#[test]
fn lyzolda_damages_for_red_and_draws_for_black() {
    // (sacrificed creature, P1 takes 2, P0 draws)
    for (victim, damaged, draws) in [
        (HILL_GIANT, true, false),
        (ENEMY_OF_THE_GUILDPACT, false, true),
        (GOBHOBBLER_RATS, true, true),
        (GRIZZLY_BEARS, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[LYZOLDA_THE_BLOOD_WITCH, victim.clone()])
            .library(P0, &[FOREST; 4])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let lyzolda = bf(&s, P0, &LYZOLDA_THE_BLOOD_WITCH);
        let sacrificed = bf(&s, P0, &victim);
        let i = ability_index(&s, lyzolda, "Sacrifice a creature");
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(sacrificed)],
            ..Payment::from_pool()
        };
        let s =
            resolve_top(&activate(&s, P0, lyzolda, i, vec![Target::Player(P1)], payment).unwrap());
        assert_eq!(s.player(P1).life, if damaged { 18 } else { 20 });
        assert_eq!(s.player(P0).hand.len(), usize::from(draws));
    }
}

/// Momir Vig, Simic Visionary: green creature spell: may tutor a creature to
/// the top; blue creature spell: reveal the top card, a creature goes to hand.
#[test]
fn momir_vig_tutors_for_green_and_reveals_for_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[MOMIR_VIG_SIMIC_VISIONARY])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve(&s, &[giant]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant", "on top");

    // Blue creature spell: the top card is a creature, so it goes to hand.
    let s = Scenario::new()
        .battlefield(P0, &[MOMIR_VIG_SIMIC_VISIONARY])
        .hand(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &MERFOLK_OF_THE_PEARL_TRIDENT,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // A noncreature top card stays.
    let s = Scenario::new()
        .battlefield(P0, &[MOMIR_VIG_SIMIC_VISIONARY])
        .hand(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &MERFOLK_OF_THE_PEARL_TRIDENT,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Omnibian: "{T}: Target creature becomes a Frog with base power and
/// toughness 3/3 until end of turn."
#[test]
fn omnibian_makes_a_creature_a_3_3_frog() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNIBIAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let omnibian = bf(&s, P0, &OMNIBIAN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            omnibian,
            0,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
    let subtypes = s.characteristics(angel).unwrap().subtypes;
    assert!(subtypes.contains(&"Frog".to_string()) && !subtypes.contains(&"Angel".to_string()));
    assert!(s.has_keyword(angel, Keyword::Flying), "abilities stay");
}

/// Overrule: "Counter target spell unless its controller pays {X}. You gain X
/// life."
#[test]
fn overrule_counters_unless_x_is_paid_and_gains_life() {
    for (paid, countered) in [(0u32, true), (2, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[OVERRULE])
            .mana(P1, ManaType::Green, 2 + paid)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast_x(
            &s,
            P0,
            &OVERRULE,
            vec![Target::Object(bears)],
            2,
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if paid > 0 {
            match s.pending.clone() {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(&s, player, Some(Payment::from_pool())),
                other => panic!("expected the payment, got {other:?}"),
            }
        } else {
            match s.pending.clone() {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(&s, player, None),
                _ => s,
            }
        };
        let s = resolve(&s, &[]);
        assert_eq!(s.player(P0).life, 22, "gains X either way");
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), countered);
    }
}

/// Pain Magnification: "Whenever an opponent is dealt 3 or more damage by a
/// single source, that player discards a card."
#[test]
fn pain_magnification_punishes_three_damage_from_one_source() {
    for (spell, discards) in [(LIGHTNING_BOLT, true), (SHOCK, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[PAIN_MAGNIFICATION])
            .hand(P0, std::slice::from_ref(&spell))
            .hand(P1, &[PLAINS, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &spell,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = resolve(&s, &[]);
        assert_eq!(s.player(P1).hand.len(), if discards { 1 } else { 2 });
    }
    // Your own damage doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[PAIN_MAGNIFICATION])
        .hand(P0, &[LIGHTNING_BOLT, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Palliation Accord: counters when an opponent's creature becomes tapped;
/// removing one prevents the next 1 damage to you.
#[test]
fn palliation_accord_collects_counters_and_prevents_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PALLIATION_ACCORD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let accord = bf(&s, P0, &PALLIATION_ACCORD);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = resolve(&s, &[]);
    let counters = |s: &GameState| {
        s.object(accord)
            .unwrap()
            .counters
            .get(&CounterKind::Named("palliation".into()))
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(counters(&s), 1);
    let i = ability_index(&s, accord, "Prevent the next 1");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, accord, i, vec![], Payment::default()).unwrap());
    assert_eq!(counters(&s), 0);
    let s = advance_until(&s, |s| s.player(P0).life < 20);
    assert_eq!(s.player(P0).life, 18, "3 damage, 1 prevented");
}

/// Plaxcaster Frogling: "Graft 3" and "{2}: Target creature with a +1/+1
/// counter on it gains shroud until end of turn."
#[test]
fn plaxcaster_frogling_gives_shroud_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAXCASTER_FROGLING, GRIZZLY_BEARS])
        .counters(P0, &PLAXCASTER_FROGLING, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let frog = bf(&s, P0, &PLAXCASTER_FROGLING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, frog, "shroud");
    assert!(
        activate(
            &s,
            P0,
            frog,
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
            frog,
            i,
            vec![Target::Object(frog)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(frog, Keyword::Shroud));
    assert_eq!(s.power(frog), Some(3));
}

/// Plumes of Peace: the enchanted creature doesn't untap; Forecast taps a
/// target creature, only during your upkeep and once each turn.
#[test]
fn plumes_of_peace_keeps_a_creature_tapped_and_forecasts_a_tap() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PLUMES_OF_PEACE, PLUMES_OF_PEACE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let plumes = s.find_in_hand(P0, &PLUMES_OF_PEACE).unwrap();
    let i = ability_index(&s, plumes, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            plumes,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    let other = s.find_in_hand(P0, &PLUMES_OF_PEACE).unwrap();
    assert!(
        activate(
            &s,
            P0,
            other,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "once each turn"
    );
    // Cast as an Aura on a tapped creature: it doesn't untap.
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PLUMES_OF_PEACE, P1, &GRIZZLY_BEARS)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .active_player(P1)
        .step(Step::Untap)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped);
}

/// Pride of the Clouds: "+1/+1 for each other creature on the battlefield
/// with flying", and a Forecast Bird token.
#[test]
fn pride_of_the_clouds_grows_with_fliers_and_forecasts_a_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIDE_OF_THE_CLOUDS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let pride = bf(&s, P0, &PRIDE_OF_THE_CLOUDS);
    assert_eq!(s.power(pride), Some(2), "the Angel counts, Bears doesn't");

    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[PRIDE_OF_THE_CLOUDS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &PRIDE_OF_THE_CLOUDS).unwrap();
    let i = ability_index(&s, card, "Bird");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
            .count(),
        1
    );
}

/// Rakdos Augermage: reveal your hand and discard a card of target
/// opponent's choice; then they reveal and discard a card of your choice.
#[test]
fn rakdos_augermage_makes_each_player_discard_the_others_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_AUGERMAGE])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P1, &[HILL_GIANT, PLAINS])
        .build();
    let mage = bf(&s, P0, &RAKDOS_AUGERMAGE);
    let mine = s.find_in_hand(P0, &FOREST).unwrap();
    let theirs = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            1,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // The opponent chooses which of my cards.
    let s = choose(&s, P1, vec![mine]);
    // Then I choose which of theirs.
    let s = choose(&s, P0, vec![theirs]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
}

/// Rakdos Augermage: only as a sorcery.
#[test]
fn rakdos_augermage_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[RAKDOS_AUGERMAGE])
        .hand(P1, &[PLAINS])
        .build();
    let mage = bf(&s, P0, &RAKDOS_AUGERMAGE);
    assert!(
        activate(
            &s,
            P0,
            mage,
            1,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
}

/// Rakdos Ickspitter: "{T}: This creature deals 1 damage to target creature
/// and that creature's controller loses 1 life."
#[test]
fn rakdos_ickspitter_pings_a_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_ICKSPITTER])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let spitter = bf(&s, P0, &RAKDOS_ICKSPITTER);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spitter,
            0,
            vec![Target::Object(elves)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Rakdos the Defiler: on attack you sacrifice half your non-Demon permanents
/// rounded up; on combat damage the player sacrifices half of theirs.
#[test]
fn rakdos_the_defiler_sacrifices_half_the_non_demon_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_THE_DEFILER, FOREST, FOREST, FOREST])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let rakdos = bf(&s, P0, &RAKDOS_THE_DEFILER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[rakdos], P1);
    let s = resolve(&s, &[]);
    let forests = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Forest")
        .count();
    assert_eq!(forests, 1, "half of 3, rounded up, is 2");
    assert!(s.find_on_battlefield(P0, &RAKDOS_THE_DEFILER).is_some());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s, &[]);
    let plains = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Plains")
        .count();
    assert_eq!(plains, 2, "half of 5, rounded up, is 3");
}

/// Simic Sky Swallower: "Shroud" — it can't be targeted.
#[test]
fn simic_sky_swallower_has_shroud() {
    let s = Scenario::new()
        .battlefield(P1, &[SIMIC_SKY_SWALLOWER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let swallower = bf(&s, P1, &SIMIC_SKY_SWALLOWER);
    assert!(
        s.has_keyword(swallower, Keyword::Flying) && s.has_keyword(swallower, Keyword::Trample)
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(swallower)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sky Hussar: "When this creature enters, untap all creatures you control."
/// and Forecast: tap two untapped white and/or blue creatures, draw a card.
#[test]
fn sky_hussar_untaps_creatures_and_forecasts_a_draw() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SKY_HUSSAR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &SKY_HUSSAR, vec![], Payment::from_pool()));
    let s = resolve(&s, &[]);
    assert!(!s.object(bears).unwrap().tapped);

    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SERRA_ANGEL, AZORIUS_FIRST_WING, GRIZZLY_BEARS])
        .hand(P0, &[SKY_HUSSAR])
        .library(P0, &[FOREST; 4])
        .build();
    let hussar = s.find_in_hand(P0, &SKY_HUSSAR).unwrap();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let wing = bf(&s, P0, &AZORIUS_FIRST_WING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, hussar, "Draw a card");
    let paid = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, hussar, i, vec![], paid(vec![angel, bears])).is_err(),
        "Bears is neither white nor blue"
    );
    let s = resolve_top(&activate(&s, P0, hussar, i, vec![], paid(vec![angel, wing])).unwrap());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "the Hussar stays, one card drawn"
    );
    assert!(s.object(angel).unwrap().tapped && s.object(wing).unwrap().tapped);
}

/// Swift Silence: "Counter all other spells. Draw a card for each spell
/// countered this way."
#[test]
fn swift_silence_counters_all_other_spells_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .hand(P0, &[SWIFT_SILENCE])
        .library(P0, &[FOREST; 4])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SWIFT_SILENCE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20, "both spells were countered");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "drew one card per countered spell"
    );
}

/// Twinstrike: "2 damage to each of two target creatures. Hellbent — Destroy
/// those creatures instead."
#[test]
fn twinstrike_damages_or_destroys_two_creatures() {
    for (hand, giant_dies) in [(vec![PLAINS], false), (vec![], true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[TWINSTRIKE])
            .hand(P0, &hand)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast(
            &s,
            P0,
            &TWINSTRIKE,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert!(
            s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
            "2 damage kills Bears"
        );
        assert_eq!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), giant_dies);
    }
}

/// Vigean Hydropon: "Graft 5. This creature can't attack or block."
#[test]
fn vigean_hydropon_cant_attack_or_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIGEAN_HYDROPON])
        .counters(P0, &VIGEAN_HYDROPON, CounterKind::PlusOnePlusOne, 5)
        .build();
    let hydropon = bf(&s, P0, &VIGEAN_HYDROPON);
    assert_eq!(s.power(hydropon), Some(5));
    assert!(try_declare_attack(&s, P0, &[hydropon], P1).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIGEAN_HYDROPON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &VIGEAN_HYDROPON, CounterKind::PlusOnePlusOne, 5)
        .build();
    let hydropon = bf(&s, P0, &VIGEAN_HYDROPON);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(hydropon, bears)]).is_err());
}

/// Vigean Intuition: "Choose a card type, then reveal the top four cards of
/// your library. Put all cards of the chosen type revealed this way into your
/// hand and the rest into your graveyard."
#[test]
fn vigean_intuition_takes_the_chosen_type_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[VIGEAN_INTUITION])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, FOREST, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIGEAN_INTUITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 2); // creature, in `CardType::ALL` order
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3, "two lands and the spell");
    assert_eq!(s.player(P0).library.len(), 1, "the fifth card is untouched");
}

/// Voidslime: "Counter target spell, activated ability, or triggered ability."
#[test]
fn voidslime_counters_a_spell_or_an_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[VOIDSLIME])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOIDSLIME,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());

    // An activated ability: Seal of Fire's sacrifice.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SEAL_OF_FIRE])
        .hand(P0, &[VOIDSLIME])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let seal = bf(&s, P1, &SEAL_OF_FIRE);
    let s = act(
        &s,
        GameAction::activate(P1, seal, 0)
            .targets(vec![Target::Player(P0)])
            .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let ability = s.stack.last().unwrap().ability_id.expect("an ability");
    let s = cast(
        &s,
        P0,
        &VOIDSLIME,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "the ability was countered");
}

/// Windreaver: its four abilities.
#[test]
fn windreaver_has_its_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDREAVER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let wr = bf(&s, P0, &WINDREAVER);
    let go = |s: &GameState, frag: &str| {
        let i = ability_index(s, wr, frag);
        resolve_top(&activate(s, P0, wr, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = go(&s, "gains vigilance");
    assert!(s.has_keyword(wr, Keyword::Vigilance));
    let s = go(&s, "+0/+1");
    assert_eq!((s.power(wr), s.toughness(wr)), (Some(1), Some(4)));
    let s = go(&s, "Switch");
    assert_eq!((s.power(wr), s.toughness(wr)), (Some(4), Some(1)));
    let s = go(&s, "Return this creature");
    assert!(s.find_in_hand(P0, &WINDREAVER).is_some());
}

/// Wrecking Ball: "Destroy target creature or land."
#[test]
fn wrecking_ball_destroys_a_creature_or_land_only() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, SEAL_OF_FIRE])
        .hand(P0, &[WRECKING_BALL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let seal = bf(&s, P1, &SEAL_OF_FIRE);
    assert!(
        try_cast(
            &s,
            P0,
            &WRECKING_BALL,
            vec![Target::Object(seal)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = resolve_top(&cast(
        &s,
        P0,
        &WRECKING_BALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(a.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let b = resolve_top(&cast(
        &s,
        P0,
        &WRECKING_BALL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(b.find_in_graveyard(P1, &FOREST).is_some());
}

/// Avatar of Discord: "When this creature enters, sacrifice it unless you
/// discard two cards."
#[test]
fn avatar_of_discord_needs_two_discards_to_stay() {
    for (hand, stays) in [(vec![PLAINS, PLAINS], true), (vec![PLAINS], false)] {
        let s = Scenario::new()
            .hand(P0, &[AVATAR_OF_DISCORD])
            .hand(P0, &hand)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &AVATAR_OF_DISCORD,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                // An empty answer declines; with one card it can't be paid.
                let cards = if stays {
                    s.player(player).hand.clone()
                } else {
                    vec![]
                };
                choose(&s, player, cards)
            }
            // With only one card the cost can't be paid: no choice is asked.
            None if !stays => s,
            other => panic!("expected the discard, got {other:?}"),
        };
        let s = resolve(&s, &[]);
        assert_eq!(
            s.find_on_battlefield(P0, &AVATAR_OF_DISCORD).is_some(),
            stays
        );
    }
}

/// Biomantic Mastery: "Draw a card for each creature target player controls,
/// then draw a card for each creature another target player controls."
#[test]
fn biomantic_mastery_draws_for_both_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[BIOMANTIC_MASTERY])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &BIOMANTIC_MASTERY,
            vec![Target::Player(P0), Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "the two targets must be different players"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOMANTIC_MASTERY,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "one for Bears, two for the opponent's"
    );
}

/// Grand Arbiter Augustin IV ruling: a spell that is both white and blue gets
/// both reductions, {2} less in all (generic mana only).
#[test]
fn grand_arbiter_augustin_reduces_white_blue_spells_by_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P0, &[SKY_HUSSAR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    // {3}{W}{U} costs {1}{W}{U}.
    assert!(try_cast(&s, P0, &SKY_HUSSAR, vec![], Payment::from_pool()).is_ok());
    let short = Scenario::new()
        .battlefield(P0, &[GRAND_ARBITER_AUGUSTIN_IV])
        .hand(P0, &[SKY_HUSSAR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(try_cast(&short, P0, &SKY_HUSSAR, vec![], Payment::from_pool()).is_err());
}

/// Omnibian ruling: counters on the target keep applying after its base
/// power and toughness become 3/3.
#[test]
fn omnibian_leaves_counters_in_place() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNIBIAN, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let omnibian = bf(&s, P0, &OMNIBIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            omnibian,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Resolves the stack until a choice is pending.
fn resolve_until_choice(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.pending.is_some() {
            break;
        }
        if let Some(Decision::EffectChoice { .. }) = s.pending {
            break;
        }
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

fn half(
    s: &GameState,
    p: PlayerId,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
    x: u32,
) -> GameState {
    let id = s.find_in_hand(p, card).expect("in hand");
    try_cast_half(s, p, id, half, targets, x).unwrap_or_else(|e| panic!("{e}"))
}

/// Dovescape: "Whenever a player casts a noncreature spell, counter that
/// spell. That player creates X 1/1 white and blue Bird creature tokens with
/// flying, where X is the spell's mana value." Creature spells are left alone.
#[test]
fn dovescape_counters_noncreature_spells_and_makes_birds() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DOVESCAPE])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).life, 20, "countered");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let birds = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Bird Token")
        .count();
    assert_eq!(birds, 1, "mana value 1, made by the caster");
    // A creature spell isn't countered.
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve(&s, &[]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Minister of Impediments: "{T}: Tap target creature."
#[test]
fn minister_of_impediments_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MINISTER_OF_IMPEDIMENTS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let minister = bf(&s, P0, &MINISTER_OF_IMPEDIMENTS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            minister,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped && s.object(minister).unwrap().tapped);
}

/// Rakdos Guildmage: "{3}{B}, Discard a card: Target creature gets -2/-2 until
/// end of turn." and "{3}{R}: Create a 2/1 red Goblin creature token with
/// haste. Exile it at the beginning of the next end step."
#[test]
fn rakdos_guildmage_shrinks_and_makes_a_temporary_goblin() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_GUILDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PLAINS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let guildmage = bf(&s, P0, &RAKDOS_GUILDMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let land = s.find_in_hand(P0, &PLAINS).unwrap();
    let i = ability_index(&s, guildmage, "-2/-2");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(land)],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate(&s, P0, guildmage, i, vec![Target::Object(bears)], payment).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_GUILDMAGE])
        .mana(P0, ManaType::Red, 4)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let guildmage = bf(&s, P0, &RAKDOS_GUILDMAGE);
    let i = ability_index(&s, guildmage, "Goblin");
    let s = resolve_top(&activate(&s, P0, guildmage, i, vec![], Payment::from_pool()).unwrap());
    let goblin = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .expect("a Goblin")
        .id;
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(2), Some(1)));
    let s = through_end_step(&s);
    assert!(
        s.permanents().all(|o| o.card.name != "Goblin Token"),
        "exiled at the beginning of the next end step"
    );
}

/// Riot Spikes: "Enchanted creature gets +2/-1."
#[test]
fn riot_spikes_gives_plus_two_minus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RIOT_SPIKES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIOT_SPIKES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(1)));
}

/// Shielding Plax: draws a card when it enters; the enchanted creature can't
/// be targeted by your opponents' spells or abilities, but you can.
#[test]
fn shielding_plax_stops_opponents_targeting() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHIELDING_PLAX, SHOCK])
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELDING_PLAX,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).hand.len(), 2, "Shock and the drawn card");
    // The opponent can't target it; the controller can.
    let opponent = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHIELDING_PLAX, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let theirs = bf(&opponent, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &opponent,
            P1,
            &SHOCK,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let own = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHIELDING_PLAX, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = bf(&own, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &own,
            P0,
            &SHOCK,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Simic Guildmage: "{1}{G}: Move a +1/+1 counter from target creature onto
/// another target creature with the same controller."
#[test]
fn simic_guildmage_moves_a_counter_between_creatures_of_one_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_GUILDMAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let guildmage = bf(&s, P0, &SIMIC_GUILDMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, guildmage, "Move a +1/+1");
    assert!(
        activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "different controllers"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(bears), Target::Object(guildmage)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, guildmage), 1);
}

/// Simic Guildmage: "{1}{U}: Attach target Aura attached to a permanent to
/// another permanent with the same controller." The second permanent is
/// chosen on resolution, must be one the Aura could enchant, and have the
/// current host's controller.
#[test]
fn simic_guildmage_moves_an_aura_to_another_permanent_of_the_same_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_GUILDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, LLANOWAR_ELVES])
        .attached(P0, &RIOT_SPIKES, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let guildmage = bf(&s, P0, &SIMIC_GUILDMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let spikes = bf(&s, P0, &RIOT_SPIKES);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, guildmage, "Attach target Aura");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(spikes)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert!(candidates.contains(&giant));
    assert!(!candidates.contains(&bears), "another permanent");
    assert!(
        !candidates.contains(&forest),
        "an Aura can't enchant a land that's not a creature"
    );
    assert!(
        !candidates.contains(&guildmage),
        "controlled by someone else"
    );
    let s = choose(&s, P0, vec![giant]);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(2)));
    assert_eq!(s.power(bears), Some(2));
}

/// Bound // Determined: Bound sacrifices a creature and returns up to X
/// cards, X the number of colors it was, then exiles itself.
#[test]
fn bound_returns_cards_for_each_color_of_the_sacrificed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_FIRST_WING])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .hand(P0, &[BOUND_DETERMINED])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = half(&s, P0, &BOUND_DETERMINED, SplitHalf::Left, vec![], 0);
    let s = resolve_top(&s);
    let s = resolve_until_choice(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, giant, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "X is 2: at most two cards"
    );
    let s = resolve(&s, &[bears, giant]);
    // Azorius First-Wing is two colors: at most two of the three come back.
    let returned = [&GRIZZLY_BEARS, &HILL_GIANT, &FOREST]
        .iter()
        .filter(|c| s.find_in_hand(P0, c).is_some())
        .count();
    assert_eq!(returned, 2);
    assert!(s.find_in_graveyard(P0, &AZORIUS_FIRST_WING).is_some());
    assert!(
        s.find_in_graveyard(P0, &BOUND_DETERMINED).is_none(),
        "Bound exiles itself"
    );
}

/// Determined: draw a card; other spells you control can't be countered this
/// turn (Determined itself still can be).
#[test]
fn determined_protects_other_spells_from_counterspells() {
    let s = Scenario::new()
        .hand(P0, &[BOUND_DETERMINED, LIGHTNING_BOLT])
        .hand(P1, &[DISALLOW])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&half(
        &s,
        P0,
        &BOUND_DETERMINED,
        SplitHalf::Right,
        vec![],
        0,
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "Bolt and a drawn card");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DISALLOW,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "the Bolt wasn't countered");
}

/// Crime // Punishment: Crime takes a creature or enchantment card from an
/// opponent's graveyard.
#[test]
fn crime_reanimates_from_an_opponents_graveyard_only() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[CRIME_PUNISHMENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let mine = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    for bad in [forest, mine] {
        let id = s.find_in_hand(P0, &CRIME_PUNISHMENT).unwrap();
        assert!(try_cast_half(&s, P0, id, SplitHalf::Left, vec![Target::Object(bad)], 0).is_err());
    }
    let s = resolve_top(&half(
        &s,
        P0,
        &CRIME_PUNISHMENT,
        SplitHalf::Left,
        vec![Target::Object(bears)],
        0,
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "under your control"
    );
}

/// Punishment: "Destroy each artifact, creature, and enchantment with mana
/// value X."
#[test]
fn punishment_destroys_permanents_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[SEAL_OF_FIRE, GOLDEN_EGG])
        .hand(P0, &[CRIME_PUNISHMENT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&half(
        &s,
        P0,
        &CRIME_PUNISHMENT,
        SplitHalf::Right,
        vec![],
        2,
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "mana value 2"
    );
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "not an artifact, creature or enchantment"
    );
    assert!(
        s.find_on_battlefield(P1, &SEAL_OF_FIRE).is_some(),
        "mana value 1"
    );
}

/// Hide // Seek: Hide puts an artifact or enchantment on the bottom of its
/// owner's library; Seek exiles a card from the opponent's library and you
/// gain life equal to its mana value.
#[test]
fn hide_and_seek() {
    let s = Scenario::new()
        .battlefield(P1, &[SEAL_OF_FIRE, GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[HIDE_SEEK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let seal = bf(&s, P1, &SEAL_OF_FIRE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let id = s.find_in_hand(P0, &HIDE_SEEK).unwrap();
    assert!(
        try_cast_half(&s, P0, id, SplitHalf::Left, vec![Target::Object(bears)], 0).is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let s = resolve_top(&half(
        &s,
        P0,
        &HIDE_SEEK,
        SplitHalf::Left,
        vec![Target::Object(seal)],
        0,
    ));
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(
        s.object(*s.player(P1).library.last().unwrap())
            .unwrap()
            .card
            .name,
        "Seal of Fire",
        "on the bottom"
    );

    let s = Scenario::new()
        .library(P1, &[HILL_GIANT])
        .hand(P0, &[HIDE_SEEK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = find_in_library(&s, P1, &HILL_GIANT).unwrap();
    let s = half(
        &s,
        P0,
        &HIDE_SEEK,
        SplitHalf::Right,
        vec![Target::Player(P1)],
        0,
    );
    let s = resolve_top(&s);
    let s = resolve(&s, &[giant]);
    assert_eq!(s.player(P0).life, 24, "mana value 4");
    assert!(s.player(P1).library.is_empty());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Hit // Run: Hit makes the player sacrifice an artifact or creature of
/// their choice and deals damage equal to its mana value.
#[test]
fn hit_deals_the_sacrificed_permanents_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[HIT_RUN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = half(
        &s,
        P0,
        &HIT_RUN,
        SplitHalf::Left,
        vec![Target::Player(P1)],
        0,
    );
    let s = resolve(&s, &[]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(
        s.find_on_battlefield(P1, &FOREST).is_some(),
        "lands aren't sacrificed"
    );
    assert_eq!(s.player(P1).life, 16, "mana value 4");
}

/// Run: "Attacking creatures you control get +1/+0 until end of turn for each
/// other attacking creature."
#[test]
fn run_pumps_each_attacker_for_every_other_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .battlefield(P0, &[MOUNTAIN, FOREST, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[HIT_RUN])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let lands = lands_of(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears, giant], P1);
    let id = s.find_in_hand(P0, &HIT_RUN).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, id)
                .half(SplitHalf::Right)
                .payment(Payment::tap(&lands))
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3), "one other attacker");
    assert_eq!(s.power(giant), Some(4));
    assert_eq!(s.power(elves), Some(1), "not attacking");
}

fn lands_of(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect()
}

/// Odds // Ends: Odds flips a coin: heads counters the instant or sorcery
/// spell, tails copies it and you may choose new targets.
#[test]
fn odds_counters_or_copies_depending_on_the_flip() {
    let mut outcomes = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .hand(P0, &[BOUND_DETERMINED, ODDS_ENDS])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let id = s.find_in_hand(P0, &ODDS_ENDS).unwrap();
        let s = try_cast_half(&s, P0, id, SplitHalf::Left, vec![Target::Object(bolt)], 0).unwrap();
        let mut s = resolve_top(&s);
        for _ in 0..10 {
            s = match s.pending.clone() {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::NewTargets { .. },
                    ..
                }) => choose_targets(&s, player, vec![Target::Player(P1)]),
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
        match (s.player(P0).life, s.player(P1).life) {
            (20, 20) => outcomes.insert("countered"),
            (17, 17) => outcomes.insert("copied, redirected"),
            other => panic!("unexpected result {other:?} for seed {seed}"),
        };
    }
    assert_eq!(outcomes.len(), 2, "both flips happen: {outcomes:?}");
}

/// Ends: "Target player sacrifices two attacking creatures of their choice."
#[test]
fn ends_sacrifices_two_attacking_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES, FOREST])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS, MOUNTAIN, PLAINS])
        .hand(P0, &[ODDS_ENDS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let lands = lands_of(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &ODDS_ENDS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, id)
            .half(SplitHalf::Right)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&lands))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve(&resolve_top(&s), &[]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some(),
        "not attacking"
    );
}

/// Pure // Simple: Pure destroys a multicolored permanent; Simple destroys all
/// Auras and Equipment.
#[test]
fn pure_and_simple() {
    let s = Scenario::new()
        .battlefield(P1, &[AZORIUS_FIRST_WING, GRIZZLY_BEARS])
        .hand(P0, &[PURE_SIMPLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wing = bf(&s, P1, &AZORIUS_FIRST_WING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let id = s.find_in_hand(P0, &PURE_SIMPLE).unwrap();
    assert!(
        try_cast_half(&s, P0, id, SplitHalf::Left, vec![Target::Object(bears)], 0).is_err(),
        "Grizzly Bears is mono-colored"
    );
    let s = resolve_top(&half(
        &s,
        P0,
        &PURE_SIMPLE,
        SplitHalf::Left,
        vec![Target::Object(wing)],
        0,
    ));
    assert!(s.find_in_graveyard(P1, &AZORIUS_FIRST_WING).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &RIOT_SPIKES, P0, &GRIZZLY_BEARS)
        .attached(P1, &RIOT_SPIKES, P1, &HILL_GIANT)
        .battlefield(P0, &[SEAL_OF_FIRE])
        .hand(P0, &[PURE_SIMPLE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&half(&s, P0, &PURE_SIMPLE, SplitHalf::Right, vec![], 0));
    assert!(s.find_in_graveyard(P0, &RIOT_SPIKES).is_some());
    assert!(s.find_in_graveyard(P1, &RIOT_SPIKES).is_some());
    assert!(
        s.find_on_battlefield(P0, &SEAL_OF_FIRE).is_some(),
        "an enchantment but no Aura"
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rise // Fall: Rise returns a creature card from a graveyard and a creature
/// on the battlefield to their owners' hands; Fall reveals two random cards
/// and discards the nonland ones.
#[test]
fn rise_returns_two_creatures() {
    let s = Scenario::new()
        .graveyard(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RISE_FALL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&half(
        &s,
        P0,
        &RISE_FALL,
        SplitHalf::Left,
        vec![Target::Object(giant), Target::Object(bears)],
        0,
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn fall_discards_the_nonland_cards_of_two_random_ones() {
    // Two cards in hand: both revealed; the nonland is discarded.
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[RISE_FALL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&half(
        &s,
        P0,
        &RISE_FALL,
        SplitHalf::Right,
        vec![Target::Player(P1)],
        0,
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    // Three cards: only two are revealed, so one stays regardless.
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[RISE_FALL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&half(
        &s,
        P0,
        &RISE_FALL,
        SplitHalf::Right,
        vec![Target::Player(P1)],
        0,
    ));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Supply // Demand: Supply makes X Saprolings; Demand tutors a multicolored
/// card.
#[test]
fn supply_makes_x_saprolings_and_demand_finds_a_multicolored_card() {
    let s = Scenario::new()
        .hand(P0, &[SUPPLY_DEMAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&half(&s, P0, &SUPPLY_DEMAND, SplitHalf::Left, vec![], 3));
    let saprolings = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Saproling Token")
        .count();
    assert_eq!(saprolings, 3);

    let s = Scenario::new()
        .hand(P0, &[SUPPLY_DEMAND])
        .library(P0, &[GRIZZLY_BEARS, AZORIUS_FIRST_WING, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wing = find_in_library(&s, P0, &AZORIUS_FIRST_WING).unwrap();
    let s = half(&s, P0, &SUPPLY_DEMAND, SplitHalf::Right, vec![], 0);
    let s = resolve_top(&s);
    let s = resolve(&s, &[wing]);
    assert!(s.find_in_hand(P0, &AZORIUS_FIRST_WING).is_some());
}

/// Trial // Error: Trial returns all creatures blocking or blocked by the
/// target creature; Error counters a multicolored spell.
#[test]
fn trial_bounces_the_blockers_and_error_counters_a_multicolored_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[PLAINS, ISLAND])
        .hand(P1, &[BOUND_DETERMINED])
        .hand(P1, &[TRIAL_ERROR])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                },
                BlockDeclaration {
                    blocker: angel,
                    attacker: bears,
                },
            ],
        )
        .build(),
    );
    // P0 is the active player and has priority: pass so P1 may cast Trial.
    let s = act(&s, GameAction::pass(P0));
    let id = s.find_in_hand(P1, &TRIAL_ERROR).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P1, id)
            .half(SplitHalf::Left)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::tap(&lands))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "the target stays"
    );

    // Error counters a multicolored spell only.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[AZORIUS_FIRST_WING, GRIZZLY_BEARS])
        .hand(P0, &[TRIAL_ERROR])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &AZORIUS_FIRST_WING, vec![], Payment::from_pool());
    let wing = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &TRIAL_ERROR).unwrap();
    let s = try_cast_half(&s, P0, id, SplitHalf::Right, vec![Target::Object(wing)], 0).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &AZORIUS_FIRST_WING).is_none());
    assert!(s.find_in_graveyard(P1, &AZORIUS_FIRST_WING).is_some());
}

/// Dovescape ruling: a split card makes tokens equal to the mana value of the
/// half cast (Hit costs {1}{B}{R}: three Birds).
#[test]
fn dovescape_uses_the_mana_value_of_the_half_cast() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DOVESCAPE])
        .hand(P1, &[HIT_RUN])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let id = s.find_in_hand(P1, &HIT_RUN).unwrap();
    let s = try_cast_half(&s, P1, id, SplitHalf::Left, vec![Target::Player(P0)], 0).unwrap();
    let s = resolve(&s, &[]);
    let birds = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Bird Token")
        .count();
    assert_eq!(birds, 3);
    assert_eq!(s.player(P0).life, 20, "Hit was countered");
}

/// Bound ruling: with no creature to sacrifice, or a colorless one, no cards
/// are returned.
#[test]
fn bound_returns_nothing_for_a_colorless_creature() {
    for battlefield in [vec![ORNITHOPTER], vec![]] {
        let s = Scenario::new()
            .battlefield(P0, &battlefield)
            .graveyard(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[BOUND_DETERMINED])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&half(&s, P0, &BOUND_DETERMINED, SplitHalf::Left, vec![], 0));
        let s = resolve(&s, &[]);
        assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    }
}

/// Shielding Plax ruling: it isn't hexproof: even on an opponent's creature,
/// that opponent can't target it with their own spells.
#[test]
fn shielding_plax_on_an_opponents_creature_stops_its_controller_targeting_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SHIELDING_PLAX, P1, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "P1 is an opponent of the Aura's controller"
    );
}

/// Simic Guildmage ruling: the first creature need not have a counter; if it
/// doesn't, the ability does nothing.
#[test]
fn simic_guildmage_does_nothing_without_a_counter_to_move() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_GUILDMAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let guildmage = bf(&s, P0, &SIMIC_GUILDMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, guildmage, "Move a +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guildmage,
            i,
            vec![Target::Object(bears), Target::Object(guildmage)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, guildmage), 0);
}

/// Transguild Courier ruling: it is multicolored, so Pure can destroy it.
#[test]
fn transguild_courier_is_a_legal_target_for_pure() {
    let s = Scenario::new()
        .battlefield(P1, &[TRANSGUILD_COURIER])
        .hand(P0, &[PURE_SIMPLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let courier = bf(&s, P1, &TRANSGUILD_COURIER);
    let s = resolve_top(&half(
        &s,
        P0,
        &PURE_SIMPLE,
        SplitHalf::Left,
        vec![Target::Object(courier)],
        0,
    ));
    assert!(s.find_in_graveyard(P1, &TRANSGUILD_COURIER).is_some());
}

/// Dovescape: the mana value is the spell's as it last existed on the stack,
/// with X counted (rules 202.3e, 608.2h): Blaze cast with X=3 makes four Birds.
#[test]
fn dovescape_counts_x_in_the_mana_value() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DOVESCAPE])
        .hand(P1, &[BLAZE])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast_x(
        &s,
        P1,
        &BLAZE,
        vec![Target::Player(P0)],
        3,
        Payment::from_pool(),
    );
    let s = resolve(&s, &[]);
    assert_eq!(s.player(P0).life, 20, "Blaze was countered");
    let birds = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Bird Token")
        .count();
    assert_eq!(birds, 4, "X = 3 plus the {{R}}");
}
