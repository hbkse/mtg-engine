//! Behaviour tests for the multicolored Bloomburrow Commander (BLC) cards,
//! each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn made(token: &OracleId) -> CardDefinition {
    cards::token(token).unwrap()
}

/// A {0} instant doing this.
fn free_spell(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

fn cast_named(s: &GameState, player: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, vec![], Payment::from_pool()).unwrap()
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Arthur, Marigold Knight ---------------------------------------------------

fn arthur_attacks(others: &[OracleId], library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARTHUR_MARIGOLD_KNIGHT])
        .battlefield(P0, others)
        .library(P0, library)
        .build();
    let all = s.permanents_controlled_by(P0);
    attack(&s, P0, &all, P1)
}

#[test]
fn arthur_needs_another_attacker() {
    let s = arthur_attacks(&[], &[SERRA_ANGEL]);
    assert!(s.stack.is_empty());
    // Another creature that stays home isn't enough.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARTHUR_MARIGOLD_KNIGHT, GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &ARTHUR_MARIGOLD_KNIGHT), Keyword::Haste));
    let arthur = bf(&s, P0, &ARTHUR_MARIGOLD_KNIGHT);
    assert!(attack(&s, P0, &[arthur], P1).stack.is_empty());
}

/// The creature comes from the top six, tapped and attacking, deals its
/// damage, and goes back to hand at end of combat.
#[test]
fn arthur_borrows_a_creature_for_the_combat() {
    let library = [
        FOREST,
        FOREST,
        SHOCK,
        SERRA_ANGEL,
        FOREST,
        FOREST,
        HILL_GIANT,
        FOREST,
    ];
    let s = resolve_top(&arthur_attacks(&[GRIZZLY_BEARS], &library));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let pick = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    assert!(pick(vec![giant]).is_err(), "the seventh card");
    assert!(pick(vec![shock]).is_err(), "not a creature");
    let taken = pick(vec![angel]).unwrap();
    let there = bf(&taken, P0, &SERRA_ANGEL);
    let object = taken.object(there).unwrap();
    assert!(object.tapped && object.attacking.is_some());
    assert_eq!(taken.player(P0).library.len(), 7);
    assert_eq!(
        taken.player(P0).library.first(),
        s.player(P0).library.get(6),
        "the rest went to the bottom"
    );
    assert!(taken.stack.is_empty(), "nothing until end of combat");
    let end = advance_until(&taken, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(end.player(P1).life, 20 - 4 - 2 - 4);
    let end = resolve_top(&end);
    assert!(end.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // Declined: every card goes to the bottom, and nothing comes back.
    let none = pick(vec![]).unwrap();
    assert_eq!(none.player(P0).library.len(), 8);
    let main = advance_until(&none, |s| s.turn.step == Step::PostcombatMain);
    assert!(main.player(P0).hand.is_empty());
}

// ----- Bello, Bard of the Brambles -----------------------------------------------

/// On your turn your artifacts and enchantments with mana value 4 or more
/// are 4/4 hasty indestructible Elementals; not the cheap ones, the
/// Equipment, the Auras or an opponent's, and nothing on their turn.
#[test]
fn bello_animates_on_your_turn() {
    let equipment = CardDefinition::equipment(
        OracleId::new("blc-equipment"),
        "Big Equipment",
        "{5}",
        "{1}",
    );
    let position = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(
                P0,
                &[
                    BELLO_BARD_OF_THE_BRAMBLES,
                    GILDED_LOTUS,
                    MIND_STONE,
                    FUTURE_SIGHT,
                ],
            )
            .permanent(P0, equipment.clone())
            .battlefield(P1, &[GILDED_LOTUS])
            .attached(P0, &SERRAS_EMBRACE, P0, &BELLO_BARD_OF_THE_BRAMBLES)
            .build()
    };
    let s = position(P0);
    for card in [&GILDED_LOTUS, &FUTURE_SIGHT] {
        let id = bf(&s, P0, card);
        assert!(s.is_creature(id));
        assert_eq!(pt(&s, id), (4, 4));
        assert!(s.has_keyword(id, Keyword::Haste) && s.has_keyword(id, Keyword::Indestructible));
        assert!(s.characteristics(id).unwrap().has_subtype("Elemental"));
    }
    let lotus = bf(&s, P0, &GILDED_LOTUS);
    assert!(
        s.characteristics(lotus)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert!(!s.is_creature(bf(&s, P0, &MIND_STONE)), "mana value 2");
    assert!(!s.is_creature(named(&s, P0, "Big Equipment")[0]));
    assert!(!s.is_creature(bf(&s, P0, &SERRAS_EMBRACE)));
    assert!(!s.is_creature(bf(&s, P1, &GILDED_LOTUS)));
    let theirs = position(P1);
    assert!(!theirs.is_creature(bf(&theirs, P0, &GILDED_LOTUS)));
}

/// Combat damage to a player draws a card. Bello losing its abilities
/// changes nothing this turn: its effect starts applying before that
/// (613.6, its ruling).
#[test]
fn bello_draws_and_survives_losing_its_abilities() {
    let silence = free_spell(
        "Silence All",
        Effect::Continuous {
            what: Objects::Matching(ObjectFilter::creature().subtype("Bard")),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BELLO_BARD_OF_THE_BRAMBLES, GILDED_LOTUS])
        .card_in_hand(P0, silence)
        .unknown_library(P0, 3)
        .build();
    let lotus = bf(&s, P0, &GILDED_LOTUS);
    let s = resolve_top(&cast_named(&s, P0, "Silence All"));
    assert_eq!(pt(&s, lotus), (4, 4));
    assert!(s.has_keyword(lotus, Keyword::Haste));
    let s = resolve_stack(&hit_unblocked(&s, lotus));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Fisher's Talent -----------------------------------------------------------

fn fisher_upkeep(level: u32, library: &[OracleId]) -> GameState {
    let mut scenario = Scenario::new()
        .battlefield(P0, &[FISHERS_TALENT])
        .library(P0, library);
    if level > 1 {
        scenario = scenario.class_level(P0, &FISHERS_TALENT, level);
    }
    resolve_top(&at_upkeep_of(scenario, P0))
}

/// A land on top may be revealed for a Fish; the card is drawn either way.
#[test]
fn fishers_talent_fishes_with_a_land() {
    let s = fisher_upkeep(1, &[FOREST, SHOCK]);
    let revealed = option(&s, P0, 1);
    assert_eq!(named(&revealed, P0, "Fish Token").len(), 1);
    assert!(revealed.find_in_hand(P0, &FOREST).is_some());
    assert!(log_names(&revealed, P1, "Forest"), "revealed");
    let kept = option(&s, P0, 0);
    assert!(named(&kept, P0, "Fish Token").is_empty());
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    // A nonland card can't be revealed.
    let s = fisher_upkeep(1, &[SHOCK, FOREST]);
    assert!(s.pending.is_none());
    assert!(named(&s, P0, "Fish Token").is_empty());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Level 2 makes Sharks of Fish; level 3 makes Octopuses of those Sharks.
#[test]
fn fishers_talent_replaces_the_catch() {
    let size = |level, name: &str| {
        let s = option(&fisher_upkeep(level, &[FOREST, SHOCK]), P0, 1);
        let caught = named(&s, P0, name);
        assert_eq!(caught.len(), 1, "level {level}");
        assert_eq!(s.permanents_controlled_by(P0).len(), 2);
        pt(&s, caught[0])
    };
    assert_eq!(size(2, "Shark Token"), (3, 3));
    assert_eq!(size(3, "Octopus Token"), (8, 8));
}

/// The replacements apply to any Fish or Shark you'd create, however many,
/// keep what else the effect says ("tapped"), and leave other tokens and
/// an opponent's alone (its rulings).
#[test]
fn fishers_talent_replaces_other_effects_tokens() {
    let catch = |player, token: &OracleId| {
        let spell = free_spell(
            "Catch",
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(made(token)),
                count: Amount::Fixed(2),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        );
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[FISHERS_TALENT])
            .class_level(P0, &FISHERS_TALENT, 2)
            .card_in_hand(player, spell)
            .build();
        resolve_top(&cast_named(&s, player, "Catch"))
    };
    let fish = &cards::token_ids::FISH_1_1_BLUE;
    let s = catch(P0, fish);
    let sharks = named(&s, P0, "Shark Token");
    assert_eq!(sharks.len(), 2);
    assert!(sharks.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = catch(P0, &cards::token_ids::SHARK_3_3_BLUE);
    assert_eq!(named(&s, P0, "Shark Token").len(), 2, "level 2 only");
    let s = catch(P0, &cards::token_ids::SQUIRREL);
    assert_eq!(named(&s, P0, "Squirrel Token").len(), 2);
    let s = catch(P1, fish);
    assert_eq!(named(&s, P1, "Fish Token").len(), 2);
}

// ----- Flubs, the Fool -----------------------------------------------------------

#[test]
fn flubs_draws_with_an_empty_hand_and_discards_otherwise() {
    let s = Scenario::new()
        .battlefield(P0, &[FLUBS_THE_FOOL])
        .hand(P0, &[FOREST, FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    // A land: two cards left, one of them discarded.
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    // The additional land, the last card in hand: a card is drawn.
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Casting triggers it too, before the spell resolves; an opponent's
/// spell or land doesn't.
#[test]
fn flubs_triggers_on_your_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[FLUBS_THE_FOOL])
        .card_in_hand(P0, free_spell("Nothing Much", Effect::gain_life(1)))
        .card_in_hand(P1, free_spell("Their Spell", Effect::gain_life(1)))
        .unknown_library(P0, 2)
        .build();
    let theirs = act(&s, GameAction::pass(P0));
    assert_eq!(cast_named(&theirs, P1, "Their Spell").stack.len(), 1);
    let s = cast_named(&s, P0, "Nothing Much");
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 20, "the spell is still on the stack");
}

// ----- Hazel of the Rootbloom ----------------------------------------------------

/// {T}, pay 2 life, tap X untapped tokens (creature or not, summoning sick
/// or not): X mana, each of any color.
#[test]
fn hazel_adds_mana_for_tapped_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZEL_OF_THE_ROOTBLOOM, GRIZZLY_BEARS])
        .permanent(P0, made(&cards::token_ids::FOOD))
        .permanent(P0, made(&cards::token_ids::SQUIRREL))
        .permanent_tapped(P0, made(&cards::token_ids::HAMSTER))
        .permanent(P1, made(&cards::token_ids::SQUIRREL))
        .build();
    let hazel = bf(&s, P0, &HAZEL_OF_THE_ROOTBLOOM);
    let food = named(&s, P0, "Food Token")[0];
    let squirrel = named(&s, P0, "Squirrel Token")[0];
    let hamster = named(&s, P0, "Hamster Token")[0];
    let theirs = named(&s, P1, "Squirrel Token")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let add = |tokens: Vec<ObjectId>, mana: Vec<ManaType>| {
        let x = tokens.len() as u32;
        let payment = Payment {
            additional: vec![
                AdditionalCost::Tap(tokens),
                AdditionalCost::ManaCombination {
                    source: hazel,
                    ability: 0,
                    mana,
                },
            ],
            ..Payment::default()
        };
        activate_x(&s, P0, hazel, 0, vec![], payment, x)
    };
    let s2 = add(vec![food, squirrel], vec![ManaType::Red, ManaType::White]).unwrap();
    let pool = &s2.player(P0).mana_pool;
    assert_eq!((pool.get(ManaType::Red), pool.get(ManaType::White)), (1, 1));
    assert_eq!(s2.player(P0).life, 18);
    assert!(
        [hazel, food, squirrel]
            .iter()
            .all(|id| s2.object(*id).unwrap().tapped)
    );
    for not in [hamster, theirs, bears] {
        assert!(add(vec![not], vec![ManaType::Red]).is_err());
    }
}

fn hazel_copies(token: CardDefinition) -> GameState {
    let name = token.name.clone();
    let s = Scenario::new()
        .battlefield(P0, &[HAZEL_OF_THE_ROOTBLOOM, GRIZZLY_BEARS])
        .permanent(P0, token)
        .permanent(P1, made(&cards::token_ids::FOOD))
        .build();
    let target = named(&s, P0, &name)[0];
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    // Only the one token of yours can be the target.
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(target)])
    } else {
        s
    };
    resolve_top(&s)
}

/// A Squirrel token is copied twice, any other token once.
#[test]
fn hazel_copies_a_token() {
    let s = hazel_copies(made(&cards::token_ids::FOOD));
    assert_eq!(named(&s, P0, "Food Token").len(), 2);
    let s = hazel_copies(made(&cards::token_ids::SQUIRREL));
    assert_eq!(named(&s, P0, "Squirrel Token").len(), 3);
}

// ----- Mr. Foxglove --------------------------------------------------------------

fn foxglove_attacks(mine: &[OracleId], theirs: usize) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MR_FOXGLOVE])
        .hand(P0, mine)
        .unknown_hand(P1, theirs)
        .library(P0, &[SERRA_ANGEL; 5])
        .build();
    let fox = bf(&s, P0, &MR_FOXGLOVE);
    assert!(s.has_keyword(fox, Keyword::Lifelink));
    resolve_top(&attack(&s, P0, &[fox], P1))
}

/// Fewer cards than the defending player: the difference is drawn, and
/// then nothing is put onto the battlefield.
#[test]
fn mr_foxglove_catches_up_on_cards() {
    let s = foxglove_attacks(&[GRIZZLY_BEARS], 4);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.pending.is_none());
}

/// As many or more: no draw; a creature card may be put onto the
/// battlefield.
#[test]
fn mr_foxglove_puts_a_creature_onto_the_battlefield_instead() {
    for theirs in [0, 2] {
        let s = foxglove_attacks(&[GRIZZLY_BEARS, SHOCK], theirs);
        assert_eq!(s.player(P0).library.len(), 5);
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let put = |objects| {
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects,
                },
                &ApplyFlags::NONE,
            )
        };
        assert!(put(vec![shock]).is_err());
        assert!(
            put(vec![bears])
                .unwrap()
                .find_on_battlefield(P0, &GRIZZLY_BEARS)
                .is_some()
        );
        assert_eq!(put(vec![]).unwrap().player(P0).hand.len(), 2);
    }
}

// ----- Ms. Bumbleflower ----------------------------------------------------------

#[test]
fn ms_bumbleflower_gives_and_draws_the_second_time() {
    let s = Scenario::new()
        .battlefield(P0, &[MS_BUMBLEFLOWER, GRIZZLY_BEARS])
        .card_in_hand(P0, free_spell("One", Effect::gain_life(1)))
        .card_in_hand(P0, free_spell("Two", Effect::gain_life(1)))
        .card_in_hand(P0, free_spell("Three", Effect::gain_life(1)))
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bf(&s, P0, &MS_BUMBLEFLOWER), Keyword::Vigilance));
    let go = |s: &GameState, name: &str| {
        let s = cast_named(s, P0, name);
        let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(bears)]);
        resolve_top(&s)
    };
    let s = go(&s, "One");
    assert_eq!(s.stack.len(), 1, "above the spell");
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.player(P0).library.len(), 6);
    let s = go(&s, "Two");
    assert_eq!(s.player(P0).library.len(), 4, "the second time");
    let s = go(&s, "Three");
    assert_eq!(s.player(P0).library.len(), 4, "not the third");
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(s.player(P1).hand.len(), 3);
}

// ----- Rapid Augmenter -----------------------------------------------------------

/// A 1/1 that wasn't cast gains haste, and the Augmenter grows and can't
/// be blocked.
#[test]
fn rapid_augmenter_with_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPID_AUGMENTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            free_spell(
                "Make One",
                Effect::create_tokens(made(&cards::token_ids::SQUIRREL), 1),
            ),
        )
        .build();
    let otter = bf(&s, P0, &RAPID_AUGMENTER);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_named(&s, P0, "Make One"));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let squirrel = named(&s, P0, "Squirrel Token")[0];
    assert!(s.has_keyword(squirrel, Keyword::Haste));
    assert_eq!(pt(&s, otter), (2, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[otter, squirrel], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(blocker, otter)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(blocker, squirrel)]).is_ok());
}

/// Cast creatures don't grow it; the base power counts, not the power
/// after bonuses (its rulings).
#[test]
fn rapid_augmenter_reads_base_power() {
    let creature = |power| {
        CardDefinition::creature(
            OracleId::new("blc-creature"),
            "Test Creature",
            "{0}",
            &["Bear"],
            power,
            3,
        )
    };
    let enters = |power, other: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[RAPID_AUGMENTER])
            .battlefield(P0, other)
            .card_in_hand(P0, creature(power))
            .build();
        let s = resolve_stack(&cast_named(&s, P0, "Test Creature"));
        let entered = named(&s, P0, "Test Creature")[0];
        let otter = s.object(bf(&s, P0, &RAPID_AUGMENTER)).unwrap();
        assert_eq!(otter.counter(&CounterKind::PlusOnePlusOne), 0, "cast");
        s.has_keyword(entered, Keyword::Haste)
    };
    assert!(enters(1, &[]));
    assert!(!enters(2, &[]));
    assert!(!enters(0, &[]));
    assert!(enters(1, &[GLORIOUS_ANTHEM]), "2 power, base power 1");
    assert!(!enters(0, &[GLORIOUS_ANTHEM]), "1 power, base power 0");
}

// ----- The Odd Acorn Gang --------------------------------------------------------

#[test]
fn the_odd_acorn_gang_teaches_squirrels() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ODD_ACORN_GANG, GRIZZLY_BEARS])
        .permanent(P0, made(&cards::token_ids::SQUIRREL))
        .permanent(P1, made(&cards::token_ids::SQUIRREL))
        .build();
    let gang = bf(&s, P0, &THE_ODD_ACORN_GANG);
    for k in [Keyword::Reach, Keyword::Menace, Keyword::Trample] {
        assert!(s.has_keyword(gang, k));
    }
    let squirrel = named(&s, P0, "Squirrel Token")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, gang, "Target Squirrel gets");
    let j = ability_index(&s, squirrel, "Target Squirrel gets");
    let use_on = |s: &GameState, source, i, target| {
        activate(
            s,
            P0,
            source,
            i,
            vec![Target::Object(target)],
            Payment::default(),
        )
    };
    assert!(use_on(&s, gang, i, bears).is_err(), "not a Squirrel");
    let t = use_on(&s, squirrel, j, squirrel).unwrap();
    assert!(use_on(&t, gang, i, squirrel).is_err(), "only as a sorcery");
    let t = resolve_top(&t);
    assert_eq!(pt(&t, squirrel), (3, 3));
    assert!(t.has_keyword(squirrel, Keyword::Trample));
}

/// One card however many Squirrels connect at once; none for others.
#[test]
fn the_odd_acorn_gang_draws_once_for_its_squirrels() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_ODD_ACORN_GANG, GRIZZLY_BEARS])
        .permanent(P0, made(&cards::token_ids::SQUIRREL))
        .unknown_library(P0, 4)
        .build();
    let hit = |attackers: &[ObjectId]| {
        let s = attack(&s, P0, attackers, P1);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        s.player(P0).hand.len()
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(hit(&s.permanents_controlled_by(P0)), 1);
    assert_eq!(hit(&[bears]), 0);
}

// ----- Wildsear, Scouring Maw ----------------------------------------------------

#[test]
fn wildsear_gives_enchantment_spells_cascade() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WILDSEAR_SCOURING_MAW])
        .hand(P0, &[GLORIOUS_ANTHEM, HILL_GIANT])
        .library(P0, &[FOREST, SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &WILDSEAR_SCOURING_MAW), Keyword::Trample));
    let giant = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(giant.stack.len(), 1, "not an enchantment");
    let s = cast(&s, P0, &GLORIOUS_ANTHEM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "cascade");
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "the rest on the bottom");
}

/// Only an enchantment spell cast from your hand has it.
#[test]
fn wildsear_ignores_enchantments_from_elsewhere() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WILDSEAR_SCOURING_MAW, FUTURE_SIGHT])
        .library(P0, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .build();
    let top = *s.player(P0).library.first().unwrap();
    let s = cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

// ----- Rulings of several of them ------------------------------------------------

/// Its replacements see a token that would be a copy of a Fish or Shark too
/// ("any Fish or Shark tokens you create", its ruling).
#[test]
fn fishers_talent_replaces_a_copy_of_a_fish() {
    let s = Scenario::new()
        .battlefield(P0, &[FISHERS_TALENT, HAZEL_OF_THE_ROOTBLOOM])
        .class_level(P0, &FISHERS_TALENT, 3)
        .permanent(P0, made(&cards::token_ids::FISH_1_1_BLUE))
        .build();
    let fish = named(&s, P0, "Fish Token")[0];
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(fish)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Fish Token").len(), 1);
    let caught = named(&s, P0, "Octopus Token");
    assert_eq!(caught.len(), 1);
    assert_eq!(pt(&s, caught[0]), (8, 8));
}

/// Hazel as a token can't be one of the tokens tapped: {T} taps her.
#[test]
fn hazel_as_a_token_taps_only_once() {
    let s = Scenario::new()
        .permanent(P0, {
            let mut hazel = cards::card(&HAZEL_OF_THE_ROOTBLOOM).unwrap();
            hazel.is_token = true;
            hazel
        })
        .build();
    let hazel = named(&s, P0, "Hazel of the Rootbloom")[0];
    let add = |tokens: Vec<ObjectId>, mana: Vec<ManaType>| {
        let x = tokens.len() as u32;
        let payment = Payment {
            additional: vec![
                AdditionalCost::Tap(tokens),
                AdditionalCost::ManaCombination {
                    source: hazel,
                    ability: 0,
                    mana,
                },
            ],
            ..Payment::default()
        };
        activate_x(&s, P0, hazel, 0, vec![], payment, x)
    };
    assert!(add(vec![hazel], vec![ManaType::Red]).is_err());
    assert!(add(vec![], vec![]).is_ok(), "X can be 0");
}

/// The defending player is the one Mr. Foxglove was attacking, a
/// planeswalker's controller too, even once it has died (508.5).
#[test]
fn mr_foxglove_gone_still_knows_the_defending_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MR_FOXGLOVE])
        .permanent(P1, test_jace())
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_hand(P1, 4)
        .library(P0, &[SERRA_ANGEL; 5])
        .build();
    let fox = bf(&s, P0, &MR_FOXGLOVE);
    let jace = named(&s, P1, "Test Jace")[0];
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: fox,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(fox)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MR_FOXGLOVE).is_none());
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 4);
}

/// If you can't draw, you didn't draw cards this way: a creature may be put
/// onto the battlefield.
#[test]
fn mr_foxglove_unable_to_draw_puts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MR_FOXGLOVE])
        .battlefield(P1, &[NARSET_PARTER_OF_VEILS])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, free_spell("Draw", Effect::draw(1)))
        .unknown_hand(P1, 4)
        .library(P0, &[SHOCK; 5])
        .build();
    let fox = bf(&s, P0, &MR_FOXGLOVE);
    let s = resolve_top(&cast_named(&s, P0, "Draw"));
    assert_eq!(s.player(P0).library.len(), 4);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[fox], P1));
    assert_eq!(s.player(P0).library.len(), 4);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "If it wasn't cast" (603.4) stays true for a creature that died in
/// response; a creature returned from exile wasn't cast.
#[test]
fn rapid_augmenter_grows_for_creatures_not_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPID_AUGMENTER, GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            free_spell(
                "Return",
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::creature().subtype("Bear")))
                        .named("gone"),
                    Effect::put_onto_battlefield(Objects::named("gone")),
                ]),
            ),
        )
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let otter = bf(&s, P0, &RAPID_AUGMENTER);
    let s = resolve_top(&cast_named(&s, P0, "Return"));
    assert_eq!(s.stack.len(), 1, "base power 2, not cast");
    assert_eq!(pt(&resolve_top(&s), otter), (2, 4));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(pt(&resolve_stack(&s), otter), (2, 4));
}

// ----- Octomancer ----------------------------------------------------------------

fn octomancer_cast(promised: bool) -> GameState {
    let s = plenty(Scenario::new(), P0).hand(P0, &[OCTOMANCER]).build();
    let gift = if promised {
        vec![AdditionalCost::Gift(P1)]
    } else {
        vec![]
    };
    let paid = Payment {
        additional: gift,
        ..Payment::from_pool()
    };
    resolve_stack(&cast(&s, P0, &OCTOMANCER, vec![], paid))
}

/// The gift: the opponent gets an 8/8 Octopus, which entered this turn, so
/// the end step ability copies it for you. Unpromised, nothing happens.
#[test]
fn octomancer_gives_an_octopus_and_copies_it() {
    let s = octomancer_cast(true);
    let octopus = named(&s, P1, "Octopus Token");
    assert_eq!(octopus.len(), 1);
    assert_eq!(pt(&s, octopus[0]), (8, 8));
    assert!(!s.object(octopus[0]).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(octopus[0])])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Octopus Token").len(), 1);
    let s = octomancer_cast(false);
    assert!(named(&s, P1, "Octopus Token").is_empty());
}

/// Each end step, the opponent's included; a token from an earlier turn
/// isn't a target.
#[test]
fn octomancer_needs_a_token_from_this_turn() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[OCTOMANCER])
        .permanent(P1, made(&cards::token_ids::SQUIRREL))
        .card_in_hand(
            P1,
            free_spell(
                "Make One",
                Effect::create_tokens(made(&cards::token_ids::SQUIRREL), 1),
            ),
        )
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty(), "no legal target");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&cast_named(&s, P1, "Make One"));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = resolve_stack(&if let Some(Decision::TriggerTargets { .. }) = s.pending {
        let new = *named(&s, P1, "Squirrel Token").last().unwrap();
        choose_targets(&s, P0, vec![Target::Object(new)])
    } else {
        s
    });
    assert_eq!(named(&s, P0, "Squirrel Token").len(), 1);
}

// ----- Zinnia, Valley's Voice ----------------------------------------------------

/// +1/+0 for each other creature with base power 1, bonuses not counted.
#[test]
fn zinnia_counts_creatures_with_base_power_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ZINNIA_VALLEYS_VOICE, GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .permanent(P0, made(&cards::token_ids::SQUIRREL))
        .permanent(P0, made(&cards::token_ids::FISH_1_1_BLUE))
        .permanent(P1, made(&cards::token_ids::SQUIRREL))
        .build();
    let zinnia = bf(&s, P0, &ZINNIA_VALLEYS_VOICE);
    assert!(s.has_keyword(zinnia, Keyword::Flying));
    assert_eq!(pt(&s, zinnia), (4, 4));
}

/// Offspring {2} on each creature spell you cast: paid, a 1/1 copy; a
/// creature with its own offspring has two.
#[test]
fn zinnia_gives_creature_spells_offspring() {
    let casts = |card: &OracleId, green: u32, paid: &[usize]| {
        let s = Scenario::new()
            .battlefield(P0, &[ZINNIA_VALLEYS_VOICE])
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::White, green)
            .mana(P0, ManaType::Green, green)
            .build();
        let payment = Payment {
            additional: paid.iter().map(|i| AdditionalCost::Offspring(*i)).collect(),
            ..Payment::from_pool()
        };
        try_cast(&s, P0, card, vec![], payment).map(|s| resolve_stack(&s))
    };
    let tokens = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .map(|o| pt(s, o.id))
            .collect::<Vec<_>>()
    };
    assert!(tokens(&casts(&GRIZZLY_BEARS, 1, &[]).unwrap()).is_empty());
    assert!(casts(&GRIZZLY_BEARS, 1, &[0]).is_err(), "{{2}} more");
    assert_eq!(tokens(&casts(&GRIZZLY_BEARS, 2, &[0]).unwrap()), [(1, 1)]);
    assert!(casts(&GRIZZLY_BEARS, 9, &[0, 0]).is_err(), "only once");
    // Flowerfoot Swordmaster has offspring {2} itself.
    let s = casts(&FLOWERFOOT_SWORDMASTER, 9, &[0, 1]).unwrap();
    assert_eq!(tokens(&s).len(), 2);
}

/// The spell keeps the offspring it gained, Zinnia gone or not; it's the
/// creature as printed that is copied, without offspring.
#[test]
fn zinnia_may_leave_before_the_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ZINNIA_VALLEYS_VOICE, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let zinnia = bf(&s, P0, &ZINNIA_VALLEYS_VOICE);
    let paid = Payment {
        additional: vec![AdditionalCost::Offspring(0)],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], paid);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let bolt = vec![Target::Object(zinnia)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, mountain));
    assert!(s.find_in_graveyard(P0, &ZINNIA_VALLEYS_VOICE).is_some());
    let s = resolve_stack(&s);
    let token = s.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(pt(&s, token.id), (1, 1));
    let abilities = s.abilities_of(token.id);
    assert!(!abilities.iter().any(|a| matches!(a, Ability::Offspring(_))));
}

/// Rule 107.3a: as many tokens as a spell needs mana, found by the payment.
#[test]
fn hazel_of_the_rootbloom_pays_for_a_spell() {
    let token = || CardDefinition::creature_token("Squirrel", &[Color::Green], &["Squirrel"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[HAZEL_OF_THE_ROOTBLOOM])
        .permanent(P0, token())
        .permanent(P0, token())
        .permanent(P0, token())
        .permanent(P0, token())
        .hand(P0, &[RHOX_WAR_MONK])
        .build();
    let spell = s.find_in_hand(P0, &RHOX_WAR_MONK).unwrap();
    let cast = queries::auto_payment(&s, &GameAction::cast(P0, spell).build()).unwrap();
    let s = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.permanents().filter(|o| o.tapped).count(), 4);
}
