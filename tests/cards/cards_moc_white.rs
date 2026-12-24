//! Behaviour tests for the white March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// `player`'s permanents with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn attacking(pairs: &[(ObjectId, AttackTarget)]) -> Vec<AttackDeclaration> {
    pairs
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect()
}

/// Chivalric Alliance: "Whenever you attack with two or more creatures,
/// draw a card. {2}, Discard a card: Create a 2/2 ... Knight."
#[test]
fn chivalric_alliance_draws_for_two_attackers_and_makes_knights() {
    let base = Scenario::new()
        .battlefield(P0, &[CHIVALRIC_ALLIANCE, GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let (bears, angel) = (bf(&base, P0, &GRIZZLY_BEARS), bf(&base, P0, &SERRA_ANGEL));
    let one = attack(&base, P0, &[bears], P1);
    assert!(one.stack.is_empty());
    let two = attack(&base, P0, &[bears, angel], P1);
    assert_eq!(two.stack.len(), 1);
    assert_eq!(resolve_top(&two).player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CHIVALRIC_ALLIANCE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let id = bf(&s, P0, &CHIVALRIC_ALLIANCE);
    let i = ability_index(&s, id, "Discard a card");
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, id, i, vec![], paid).unwrap());
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert_eq!(pt(&s, knight), (2, 2));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
}

/// Conjurer's Mantle: the revealed card shares a creature type with the
/// equipped creature, as it last existed if it died in response.
#[test]
fn conjurers_mantle_finds_a_card_sharing_a_type_even_if_the_creature_died() {
    for dies in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[LLANOWAR_ELVES])
            .attached(P0, &CONJURERS_MANTLE, P0, &LLANOWAR_ELVES)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    FOREST,
                    ELVISH_VISIONARY,
                    SERRA_ANGEL,
                    FOREST,
                    FOREST,
                    ELVISH_VISIONARY,
                ],
            )
            .step(Step::DeclareAttackers)
            .build();
        let elves = bf(&s, P0, &LLANOWAR_ELVES);
        assert_eq!(pt(&s, elves), (2, 2));
        assert!(s.has_keyword(elves, Keyword::Vigilance));
        let visionary = find_in_library(&s, P0, &ELVISH_VISIONARY).unwrap();
        let bear = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let mut s = attack(&s, P0, &[elves], P1);
        if dies {
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(elves)],
                Payment::from_pool(),
            ));
            assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
        }
        let s = resolve_top(&s);
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bear]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a Bear shares no type with an Elf Druid"
        );
        let s = choose(&s, P0, vec![visionary]);
        assert!(s.find_in_hand(P0, &ELVISH_VISIONARY).is_some());
        assert_eq!(s.player(P0).library.len(), 6);
    }
}

/// Darksteel Splicer: one Golem (one opponent) as it or another nontoken
/// Phyrexian you control enters; the Golem itself, a token, doesn't count.
#[test]
fn darksteel_splicer_makes_a_golem_for_each_nontoken_phyrexian() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DARKSTEEL_SPLICER, MASTER_SPLICER, GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&play(&s, P0, &DARKSTEEL_SPLICER, vec![]));
    let golems = named(&s, P0, "Phyrexian Golem Token");
    assert_eq!(golems.len(), 1);
    assert_eq!(pt(&s, golems[0]), (3, 3));
    assert!(s.has_keyword(golems[0], Keyword::Indestructible));
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(named(&s, P0, "Phyrexian Golem Token").len(), 1);
    // Master Splicer: its own Golem and Darksteel Splicer's.
    let s = resolve_stack(&play(&s, P0, &MASTER_SPLICER, vec![]));
    assert_eq!(named(&s, P0, "Phyrexian Golem Token").len(), 3);
}

/// Elspeth's Talent: the pump resolves before the loyalty ability, so the
/// Soldiers it creates aren't pumped; another planeswalker's doesn't
/// trigger it.
#[test]
fn elspeths_talent_pumps_before_the_loyalty_ability_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS, AJANI_GOLDMANE, GRIZZLY_BEARS])
        .attached(P0, &ELSPETHS_TALENT, P0, &LILIANA_VESS)
        .build();
    let (liliana, ajani, bears) = (
        bf(&s, P0, &LILIANA_VESS),
        bf(&s, P0, &AJANI_GOLDMANE),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let i = ability_index(&s, ajani, "gain 2 life");
    let other = activate(&s, P0, ajani, i, vec![], Payment::default()).unwrap();
    assert_eq!(other.stack.len(), 1);
    let i = ability_index(&s, liliana, "three 1/1 white Soldier");
    let s = activate(&s, P0, liliana, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(named(&s, P0, "Soldier Token").is_empty());
    let s = resolve_top(&s);
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 3);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
    assert_eq!(s.object(liliana).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Excise the Imperfect: the exiled permanent's controller incubates its
/// mana value.
#[test]
fn excise_the_imperfect_makes_its_controller_incubate() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EXCISE_THE_IMPERFECT])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &EXCISE_THE_IMPERFECT, vec![Target::Object(angel)]);
    exiled(&s, &SERRA_ANGEL);
    assert!(named(&s, P0, "Incubator Token").is_empty());
    let incubator = named(&s, P1, "Incubator Token");
    assert_eq!(incubator.len(), 1);
    assert_eq!(plus(&s, incubator[0]), 5);
}

/// Firemane Commando: you draw for your own two attackers; another player
/// draws for theirs only if none of them attacked you (a planeswalker you
/// control isn't you).
#[test]
fn firemane_commando_rewards_attacks_that_leave_you_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREMANE_COMMANDO, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let ours = [bf(&s, P0, &FIREMANE_COMMANDO), bf(&s, P0, &GRIZZLY_BEARS)];
    let s = resolve_stack(&attack(&s, P0, &ours, P1));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[FIREMANE_COMMANDO, LILIANA_VESS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let liliana = AttackTarget::Planeswalker(bf(&s, P0, &LILIANA_VESS));
    let you = AttackTarget::Player(P0);
    let (bears, angel) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    for (targets, drawn) in [
        ((liliana, liliana), 1),
        ((liliana, you), 0),
        ((you, you), 0),
    ] {
        let declared = attacking(&[(bears, targets.0), (angel, targets.1)]);
        let s = act(&s, GameAction::declare_attackers(P1, declared).build());
        let s = resolve_stack(&s);
        assert_eq!(s.player(P1).hand.len(), drawn, "{targets:?}");
        assert_eq!(s.player(P0).hand.len(), 0);
    }
    let declared = attacking(&[(bears, liliana)]);
    let s = act(&s, GameAction::declare_attackers(P1, declared).build());
    assert!(s.stack.is_empty());
}

/// Guardian Scalelord: backup gives a creature flying and the attack
/// trigger, whose X is that creature's power (2, and 1 for the counter).
#[test]
fn guardian_scalelord_backs_up_a_creature_that_returns_a_permanent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GUARDIAN_SCALELORD])
        .graveyard(
            P0,
            &[
                LEONIN_SCIMITAR,
                SERRA_ANGEL,
                FOREST,
                LIGHTNING_BOLT,
                ELVISH_VISIONARY,
            ],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &GUARDIAN_SCALELORD, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = attack(&at_declare_attackers(&s), P0, &[bears], P1);
    for refused in [&SERRA_ANGEL, &FOREST, &LIGHTNING_BOLT] {
        let card = s.find_in_graveyard(P0, refused).unwrap();
        let targets = vec![Target::Object(card)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err(), "{refused}");
    }
    let card = s.find_in_graveyard(P0, &ELVISH_VISIONARY).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    bf(&s, P0, &ELVISH_VISIONARY);
}

/// Nesting Dovehawk: populate at the beginning of your combat, and a
/// +1/+1 counter for the creature token that enters.
#[test]
fn nesting_dovehawk_populates_and_grows() {
    let beast = cards::token(&cards::token_ids::BEAST_3_3_GREEN).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[NESTING_DOVEHAWK])
        .permanent(P0, beast)
        .build();
    let hawk = bf(&s, P0, &NESTING_DOVEHAWK);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Beast Token").len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, hawk), 1);
    // A nontoken creature, or no creature token to copy: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[NESTING_DOVEHAWK, GRIZZLY_BEARS])
        .build();
    let hawk = bf(&s, P0, &NESTING_DOVEHAWK);
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert_eq!(plus(&s, hawk), 0);
}

/// Vulpine Harvester: one trigger for all your attacking Phyrexians; any
/// artifact card may be the target, and it returns only if its mana value
/// is at most their total power as the ability resolves (a dead one's last
/// power counts).
#[test]
fn vulpine_harvester_compares_total_power_as_it_resolves() {
    for (both, bolt, returns) in [
        (false, false, false),
        (true, false, true),
        (true, true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[VULPINE_HARVESTER, MASTER_SPLICER, GRIZZLY_BEARS])
            .graveyard(P0, &[NEVINYRRALS_DISK, GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .step(Step::DeclareAttackers)
            .build();
        let fox = bf(&s, P0, &VULPINE_HARVESTER);
        let mut attackers = vec![fox, bf(&s, P0, &GRIZZLY_BEARS)];
        if both {
            attackers.push(bf(&s, P0, &MASTER_SPLICER));
        }
        let s = attack(&s, P0, &attackers, P1);
        let disk = s.find_in_graveyard(P0, &NEVINYRRALS_DISK).unwrap();
        let mut s = choose_targets(&s, P0, vec![Target::Object(disk)]);
        assert_eq!(s.stack.len(), 1);
        if bolt {
            let targets = vec![Target::Object(fox)];
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                targets,
                Payment::from_pool(),
            ));
            assert!(s.find_on_battlefield(P0, &VULPINE_HARVESTER).is_none());
        }
        let s = resolve_top(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &NEVINYRRALS_DISK).is_some(),
            returns,
            "{both} {bolt}"
        );
    }
}

/// Wand of the Worldsoul: enters tapped; the next spell you cast this turn
/// has convoke, the one after doesn't.
#[test]
fn wand_of_the_worldsoul_gives_the_next_spell_convoke() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WAND_OF_THE_WORLDSOUL])
        .build();
    let s = play(&s, P0, &WAND_OF_THE_WORLDSOUL, vec![]);
    let wand = bf(&s, P0, &WAND_OF_THE_WORLDSOUL);
    assert!(s.object(wand).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                WAND_OF_THE_WORLDSOUL,
                LLANOWAR_ELVES,
                LLANOWAR_ELVES,
                ELVISH_VISIONARY,
                ELVISH_VISIONARY,
            ],
        )
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let of = |card: &OracleId| -> Vec<ObjectId> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
            .collect()
    };
    let convoke = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::default()
    };
    let (elves, visionaries) = (of(&LLANOWAR_ELVES), of(&ELVISH_VISIONARY));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], convoke(elves.clone())).is_err());
    let i = ability_index(&s, wand_of(&s), "next spell");
    let s = activate(&s, P0, wand_of(&s), i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], convoke(elves)));
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], convoke(visionaries)).is_err());
}

fn wand_of(s: &GameState) -> ObjectId {
    bf(s, P0, &WAND_OF_THE_WORLDSOUL)
}

/// Filigree Vector: any number of creatures and any number of artifacts, an
/// artifact creature as both; then it proliferates.
#[test]
fn filigree_vector_counts_creatures_and_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .hand(P0, &[FILIGREE_VECTOR])
        .build();
    let s = play(&s, P0, &FILIGREE_VECTOR, vec![]);
    let vector = bf(&s, P0, &FILIGREE_VECTOR);
    let (bears, thopter) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &ORNITHOPTER));
    let (ring, theirs) = (bf(&s, P0, &SOL_RING), bf(&s, P1, &SOL_RING));
    // Five creatures could be targets, so five places for them.
    let target = |id| Target::Object(id);
    let creatures = |ids: &[ObjectId]| {
        let mut all: Vec<Target> = ids.iter().map(|id| target(*id)).collect();
        all.resize(5, Target::Unchosen);
        all
    };
    let with = |ids: &[ObjectId], artifacts: &[ObjectId]| {
        let mut all = creatures(ids);
        all.extend(artifacts.iter().map(|id| target(*id)));
        let targets = GameAction::ChooseTargets {
            player: P0,
            targets: all,
        };
        apply(&s, targets, &ApplyFlags::NONE)
    };
    assert!(with(&[bears, bears], &[]).is_err());
    assert!(with(&[ring], &[]).is_err());
    assert!(with(&[], &[bears]).is_err());
    assert!(with(&[], &[ring, ring]).is_err());
    assert!(resolve_top(&with(&[], &[]).unwrap()).stack.is_empty());
    let charge = CounterKind::Named("charge".into());
    let on = |s: &GameState, id| {
        let o = s.object(id).unwrap();
        (o.counter(&CounterKind::PlusOnePlusOne), o.counter(&charge))
    };
    let done = resolve_top(&with(&[bears, thopter], &[ring, thopter, theirs, vector]).unwrap());
    let counted = [bears, thopter, ring, theirs, vector].map(|id| on(&done, id));
    assert_eq!(counted, [(1, 0), (1, 1), (0, 1), (0, 1), (0, 1)]);

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FILIGREE_VECTOR, SOL_RING, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let vector = bf(&s, P0, &FILIGREE_VECTOR);
    let i = ability_index(&s, vector, "Proliferate");
    let paid = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, vector, i, vec![], paid(vector)).is_err());
    let s = activate(&s, P0, vector, i, vec![], paid(bf(&s, P0, &SOL_RING))).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&resolve_top(&s), P0, vec![target(bears)]);
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Path of the Ghosthunter: X Spirits; then both vote.
#[test]
fn path_of_the_ghosthunter_makes_x_spirits() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PATH_OF_THE_GHOSTHUNTER])
        .build();
    let card = s.find_in_hand(P0, &PATH_OF_THE_GHOSTHUNTER).unwrap();
    let action = GameAction::cast(P0, card)
        .x(3)
        .payment(Payment::from_pool());
    let s = resolve_top(&act(&s, action.build()));
    let spirits = s.permanents().filter(|o| o.name() == "Spirit Token");
    let spirits: Vec<ObjectId> = spirits.map(|o| o.id).collect();
    assert_eq!(spirits.len(), 3);
    assert!(
        spirits
            .iter()
            .all(|id| pt(&s, *id) == (1, 1) && s.has_keyword(*id, Keyword::Flying))
    );
    let s = option(&option(&s, P0, 0), P1, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
}
