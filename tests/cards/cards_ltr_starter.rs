//! Behaviour tests for the creatures and enchantments of The Lord of the
//! Rings' Starter Kits, Jumpstart packs and Commander decks that the colour
//! files (`cards_ltr_<colour>.rs`) don't have, each checked against its oracle
//! text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The top trigger gets `targets` if it asks for them, then resolves.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    };
    resolve_top(&s)
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A creature card with these characteristics.
fn creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        subtypes,
        power,
        toughness,
    )
}

/// A test artifact with `effect` as "{0}: [text]".
fn gadget(text: &str, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-gadget"), "Gadget", "{0}")
        .with_ability(Ability::activated(vec![], vec![], effect).with_text(text))
}

/// Player 0 uses the `gadget(..)` they control.
fn use_gadget(s: &GameState) -> GameState {
    let gadget = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    resolve_top(&activate(s, P0, gadget, 0, vec![], Payment::from_pool()).unwrap())
}

/// Until a trigger of player 0's beginning of combat is on the stack or asks
/// for its targets.
fn to_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// The cards `asked` for by a mid-resolution choice of cards.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

/// Saradoc: "Whenever Saradoc or another nontoken creature you control with
/// power 2 or less enters, create a 1/1 white Halfling creature token."
#[test]
fn saradoc_makes_halflings_for_small_creatures() {
    let halflings = |s: &GameState| named(s, P0, "Halfling Token").len();
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SARADOC_MASTER_OF_BUCKLAND, BEAR_CUB, HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, P0, &SARADOC_MASTER_OF_BUCKLAND, vec![]));
    assert_eq!(halflings(&s), 1, "itself, and the token doesn't count");
    let s = resolve_stack(&play(&s, P0, &BEAR_CUB, vec![]));
    assert_eq!(halflings(&s), 2);
    let s = resolve_stack(&play(&s, P0, &HILL_GIANT, vec![]));
    assert_eq!(halflings(&s), 2, "power 3");
    // Ruling: Saradoc triggers whatever its own power is.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SARADOC_MASTER_OF_BUCKLAND])
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .build();
    let s = resolve_stack(&play(&s, P0, &SARADOC_MASTER_OF_BUCKLAND, vec![]));
    assert_eq!(halflings(&s), 1);
}

/// Saradoc: "Tap two other untapped Halflings you control: Saradoc gets +2/+0
/// and gains lifelink until end of turn."
#[test]
fn saradoc_taps_two_other_halflings() {
    let s = Scenario::new()
        .battlefield(P0, &[SARADOC_MASTER_OF_BUCKLAND, BEAR_CUB])
        .permanent(P0, creature("Pip", &["Halfling"], 1, 1))
        .permanent(P0, creature("Mer", &["Halfling"], 1, 1))
        .build();
    let saradoc = bf(&s, P0, &SARADOC_MASTER_OF_BUCKLAND);
    let bear = bf(&s, P0, &BEAR_CUB);
    let pip = named(&s, P0, "Pip")[0];
    let mer = named(&s, P0, "Mer")[0];
    let i = ability_index(&s, saradoc, "Tap two other");
    let go = |tapped: &[ObjectId]| activate(&s, P0, saradoc, i, vec![], tapping(tapped));
    assert!(go(&[pip]).is_err());
    assert!(go(&[pip, bear]).is_err());
    assert!(go(&[pip, saradoc]).is_err());
    let s = resolve_top(&go(&[pip, mer]).unwrap());
    assert_eq!(pt(&s, saradoc), (4, 4));
    assert!(s.has_keyword(saradoc, Keyword::Lifelink));
    assert!(s.object(pip).unwrap().tapped && s.object(mer).unwrap().tapped);
}

/// Elvish Mariner: attacking scries 1; "Whenever you scry, tap up to X target
/// nonland permanents, where X is the number of cards looked at while
/// scrying this way."
#[test]
fn elvish_mariner_taps_as_many_as_were_looked_at() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_MARINER])
        .battlefield(P1, &[BEAR_CUB, SOL_RING, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let mariner = bf(&s, P0, &ELVISH_MARINER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let ring = bf(&s, P1, &SOL_RING);
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&attack(&s, P0, &[mariner], P1));
    let asked = keep_all(&s);
    let targets = |s: &GameState, ids: &[ObjectId]| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: ids.iter().map(|id| obj(*id)).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(targets(&asked, &[bear, ring]).is_err(), "looked at one");
    assert!(targets(&asked, &[forest]).is_err());
    let none = resolve_stack(&targets(&asked, &[]).unwrap());
    assert!(!none.object(bear).unwrap().tapped);
    let s = resolve_top(&targets(&asked, &[bear]).unwrap());
    assert!(s.object(bear).unwrap().tapped);

    // Ruling: a scry 3 of two cards looks at two.
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_MARINER])
        .permanent(P0, gadget("{0}: Scry 3.", Effect::scry(3)))
        .battlefield(P1, &[BEAR_CUB, SOL_RING, HILL_GIANT])
        .library(P0, &[ISLAND, SWAMP])
        .build();
    let theirs = [
        bf(&s, P1, &BEAR_CUB),
        bf(&s, P1, &SOL_RING),
        bf(&s, P1, &HILL_GIANT),
    ];
    let asked = keep_all(&use_gadget(&s));
    assert!(targets(&asked, &theirs).is_err());
    let s = resolve_top(&targets(&asked, &theirs[..2]).unwrap());
    assert!(s.object(theirs[0]).unwrap().tapped && s.object(theirs[1]).unwrap().tapped);
}

/// Ringwraiths: "When this creature enters, target creature an opponent
/// controls gets -3/-3 until end of turn. If that creature is legendary, its
/// controller loses 3 life."
#[test]
fn ringwraiths_shrink_a_creature_and_hurt_a_legends_controller() {
    for (theirs, life) in [(BEAR_CUB, 20), (ISAMARU_HOUND_OF_KONDA, 17)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[RINGWRAITHS])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, std::slice::from_ref(&theirs))
            .build();
        let target = bf(&s, P1, &theirs);
        let s = play(&s, P0, &RINGWRAITHS, vec![]);
        let s = target_and_resolve(&s, vec![obj(target)]);
        assert!(s.find_in_graveyard(P1, &theirs).is_some());
        assert_eq!(s.player(P1).life, life, "{theirs}");
    }
}

/// Ringwraiths: "When the Ring tempts you, return this card from your
/// graveyard to your hand.", even if you control no creature (ruling).
#[test]
fn ringwraiths_return_when_the_ring_tempts_you() {
    let s = Scenario::new()
        .graveyard(P0, &[RINGWRAITHS])
        .graveyard(P1, &[RINGWRAITHS])
        .permanent(P0, gadget("{0}: Tempt.", Effect::ring_tempts_you()))
        .build();
    let s = resolve_stack(&use_gadget(&s));
    assert!(s.find_in_hand(P0, &RINGWRAITHS).is_some());
    assert!(s.find_in_graveyard(P1, &RINGWRAITHS).is_some());
    // From the battlefield it does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[RINGWRAITHS])
        .permanent(P0, gadget("{0}: Tempt.", Effect::ring_tempts_you()))
        .build();
    let s = resolve_stack(&use_gadget(&s));
    assert!(s.find_on_battlefield(P0, &RINGWRAITHS).is_some());
}

/// Assault on Osgiliath: "Amass Orcs X, then Goblins and Orcs you control
/// gain double strike and haste until end of turn.", and the rulings on X = 0.
#[test]
fn assault_on_osgiliath_amasses_and_arms_goblins_and_orcs() {
    let with = |scenario: Scenario| {
        plenty(scenario, P0)
            .hand(P0, &[ASSAULT_ON_OSGILIATH])
            .battlefield(P0, &[GOBLIN_PIKER, BEAR_CUB])
            .battlefield(P1, &[GOBLIN_PIKER])
            .build()
    };
    let go = |s: &GameState, x| {
        resolve_top(&cast_x(
            s,
            P0,
            &ASSAULT_ON_OSGILIATH,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    let s = with(Scenario::new());
    let s = go(&s, 3);
    let army = named(&s, P0, "Orc Army Token")[0];
    assert_eq!(pt(&s, army), (3, 3));
    let armed = |id| s.has_keyword(id, Keyword::DoubleStrike) && s.has_keyword(id, Keyword::Haste);
    assert!(armed(army));
    assert!(armed(bf(&s, P0, &GOBLIN_PIKER)));
    assert!(!armed(bf(&s, P0, &BEAR_CUB)));
    assert!(!armed(bf(&s, P1, &GOBLIN_PIKER)));
    let s = go(&with(Scenario::new()), 0);
    assert!(named(&s, P0, "Orc Army Token").is_empty(), "a 0/0 dies");
    let zombie = creature("Dead", &["Zombie", "Army"], 1, 1);
    let s = go(&with(Scenario::new().permanent(P0, zombie)), 0);
    let army = named(&s, P0, "Dead")[0];
    assert_eq!(plus_counters(&s, army), 0);
    assert!(s.characteristics(army).unwrap().has_subtype("Orc"));
    assert!(s.has_keyword(army, Keyword::DoubleStrike));
}

/// Elanor Gardner: a Food as she enters; at your end step, if you sacrificed
/// a Food this turn, you may fetch a tapped basic land.
#[test]
fn elanor_gardner_fetches_a_land_after_a_food_is_eaten() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELANOR_GARDNER])
        .library(P0, &[FOREST, OPT])
        .build();
    let s = resolve_top(&play(&s, P0, &ELANOR_GARDNER, vec![]));
    let food = named(&s, P0, "Food Token")[0];
    // No Food was sacrificed: no trigger.
    let idle = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(idle.stack.is_empty() && idle.pending.is_none());
    let i = ability_index(&s, food, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// Aragorn and Arwen, Wed: as they enter or attack, a +1/+1 counter on each
/// other creature you control and 1 life for each.
#[test]
fn aragorn_and_arwen_strengthen_the_others() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARAGORN_AND_ARWEN_WED])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&play(&s, P0, &ARAGORN_AND_ARWEN_WED, vec![]));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &HILL_GIANT)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P1, &BEAR_CUB)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &ARAGORN_AND_ARWEN_WED)), 0);

    let s = Scenario::new()
        .battlefield(P0, &[ARAGORN_AND_ARWEN_WED, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let wed = bf(&s, P0, &ARAGORN_AND_ARWEN_WED);
    let s = attack(&s, P0, &[wed], P1);
    assert!(!s.object(wed).unwrap().tapped, "vigilance");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
}

/// Sauron, the Lidless Eye: takes a creature until end of turn, untapped and
/// hasty; "{1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each
/// opponent loses 2 life."
#[test]
fn sauron_the_lidless_eye_borrows_a_creature_and_drains() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SAURON_THE_LIDLESS_EYE])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &SAURON_THE_LIDLESS_EYE, vec![]);
    let s = target_and_resolve(&s, vec![obj(giant)]);
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let i = "Creatures you control get";
    let s = resolve_top(&use_ability(&s, P0, &SAURON_THE_LIDLESS_EYE, i, vec![]).unwrap());
    assert_eq!(pt(&s, giant), (5, 3));
    assert_eq!(pt(&s, bf(&s, P0, &SAURON_THE_LIDLESS_EYE)), (6, 4));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Frodo, Determined Hero: entering or attacking, "you may attach target
/// Equipment you control with mana value 2 or 3 to Frodo."
#[test]
fn frodo_determined_hero_picks_up_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[FRODO_DETERMINED_HERO, BONESPLITTER, EMBERCLEAVE])
        .battlefield(P0, &[VULSHOK_MORNINGSTAR, DARKSTEEL_PLATE])
        .battlefield(P1, &[VULSHOK_MORNINGSTAR])
        .step(Step::DeclareAttackers)
        .build();
    let frodo = bf(&s, P0, &FRODO_DETERMINED_HERO);
    let s = attack(&s, P0, &[frodo], P1);
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(bf(&s, P0, &BONESPLITTER)).is_err(), "mana value 1");
    assert!(pick(bf(&s, P0, &EMBERCLEAVE)).is_err(), "mana value 6");
    assert!(pick(bf(&s, P1, &VULSHOK_MORNINGSTAR)).is_err());
    assert!(pick(bf(&s, P0, &DARKSTEEL_PLATE)).is_ok(), "mana value 3");
    let asked = resolve_top(&pick(bf(&s, P0, &VULSHOK_MORNINGSTAR)).unwrap());
    assert_eq!(pt(&option(&asked, P0, 0), frodo), (2, 2));
    assert_eq!(pt(&option(&asked, P0, 1), frodo), (4, 4));
}

/// Frodo, Determined Hero: "During your turn, prevent all damage that would
/// be dealt to Frodo."
#[test]
fn frodo_determined_hero_is_safe_on_your_turn() {
    for (active, safe) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[FRODO_DETERMINED_HERO, BEAR_CUB])
            .hand(active, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(active, ManaType::Red, 2)
            .build();
        let frodo = bf(&s, P0, &FRODO_DETERMINED_HERO);
        let bear = bf(&s, P0, &BEAR_CUB);
        let s = play(&s, active, &LIGHTNING_BOLT, vec![obj(frodo)]);
        assert_eq!(
            s.find_in_graveyard(P0, &FRODO_DETERMINED_HERO).is_none(),
            safe
        );
        let s = play(&s, active, &LIGHTNING_BOLT, vec![obj(bear)]);
        assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    }
}

/// Gandalf, White Rider: "Whenever you cast a spell, creatures you control
/// get +1/+0 until end of turn. Scry 1."
#[test]
fn gandalf_white_rider_rallies_with_each_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GANDALF_WHITE_RIDER, BEAR_CUB])
        .hand(P0, &[SOL_RING])
        .unknown_library(P0, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GANDALF_WHITE_RIDER)), (4, 3));
}

/// Gandalf, White Rider: "When Gandalf dies, you may put it into its owner's
/// library fifth from the top."; with fewer than four cards there, on the
/// bottom (ruling).
#[test]
fn gandalf_white_rider_goes_back_fifth_from_the_top() {
    for (library, position) in [(6, 4), (4, 4), (2, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[GANDALF_WHITE_RIDER])
            .hand(P0, &[MURDER])
            .unknown_library(P0, library)
            .mana(P0, ManaType::Black, 3)
            .build();
        let gandalf = bf(&s, P0, &GANDALF_WHITE_RIDER);
        // The cast trigger first (scry 1), then Murder, then the death.
        let s = cast(&s, P0, &MURDER, vec![obj(gandalf)], Payment::from_pool());
        let s = keep_all(&resolve_top(&s));
        let s = resolve_top(&resolve_top(&s));
        let declined = option(&s, P0, 0);
        assert!(
            declined
                .find_in_graveyard(P0, &GANDALF_WHITE_RIDER)
                .is_some()
        );
        let s = option(&s, P0, 1);
        let id = find_in_library(&s, P0, &GANDALF_WHITE_RIDER).unwrap();
        let at = s.player(P0).library.iter().position(|c| *c == id);
        assert_eq!(at, Some(position));
    }
}

/// Witch-king, Bringer of Ruin: "Whenever Witch-king attacks, defending
/// player sacrifices a creature with the least power among creatures they
/// control."; tied, they choose (ruling).
#[test]
fn witch_king_bringer_of_ruin_takes_the_weakest() {
    let with = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[WITCH_KING_BRINGER_OF_RUIN, ORNITHOPTER])
            .battlefield(P1, theirs)
            .step(Step::DeclareAttackers)
            .build();
        let king = bf(&s, P0, &WITCH_KING_BRINGER_OF_RUIN);
        resolve_top(&attack(&s, P0, &[king], P1))
    };
    let s = with(&[HILL_GIANT, BEAR_CUB]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = with(&[HILL_GIANT, BEAR_CUB, SILVERCOAT_LION]);
    let lion = bf(&s, P1, &SILVERCOAT_LION);
    let s = choose(&s, P1, vec![lion]);
    assert!(s.find_in_graveyard(P1, &SILVERCOAT_LION).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let s = with(&[]);
    assert!(s.pending.is_none() && s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Galadriel, Gift-Giver: as she enters or attacks, a counter on another
/// creature, a Food or a Treasure.
#[test]
fn galadriel_gift_giver_chooses_a_gift() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GALADRIEL_GIFT_GIVER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &GALADRIEL_GIFT_GIVER, vec![]);
    let food = resolve_top(&option(&s, P0, 1));
    assert_eq!(named(&food, P0, "Food Token").len(), 1);
    let treasure = resolve_top(&option(&s, P0, 2));
    assert_eq!(named(&treasure, P0, "Treasure Token").len(), 1);
    let s = option(&s, P0, 0);
    let galadriel = bf(&s, P0, &GALADRIEL_GIFT_GIVER);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(galadriel)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "another creature");
    let s = target_and_resolve(&s, vec![obj(bear)]);
    assert_eq!(plus_counters(&s, bear), 1);

    let s = Scenario::new()
        .battlefield(P0, &[GALADRIEL_GIFT_GIVER])
        .step(Step::DeclareAttackers)
        .build();
    let galadriel = bf(&s, P0, &GALADRIEL_GIFT_GIVER);
    let s = attack(&s, P0, &[galadriel], P1);
    let s = resolve_top(&option(&s, P0, 2));
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
}

/// The Balrog, Flame of Udûn: "When a legendary creature an opponent controls
/// dies, put The Balrog on the bottom of its owner's library.", only from the
/// battlefield (ruling).
#[test]
fn the_balrog_flame_of_udun_leaves_when_a_legend_falls() {
    let with = |theirs: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[THE_BALROG_FLAME_OF_UDUN, ISAMARU_HOUND_OF_KONDA])
            .battlefield(P1, theirs)
            .hand(P0, &[MURDER, UNSUMMON])
            .unknown_library(P0, 3)
            .build()
    };
    let kill = |s: &GameState, id| play(s, P0, &MURDER, vec![obj(id)]);
    let s = with(&[ISAMARU_HOUND_OF_KONDA, BEAR_CUB]);
    let balrog = bf(&s, P0, &THE_BALROG_FLAME_OF_UDUN);
    assert!(kill(&s, bf(&s, P1, &BEAR_CUB)).stack.is_empty());
    assert!(
        kill(&s, bf(&s, P0, &ISAMARU_HOUND_OF_KONDA))
            .stack
            .is_empty()
    );
    let dead = kill(&s, bf(&s, P1, &ISAMARU_HOUND_OF_KONDA));
    let s = resolve_top(&dead);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.name,
        "The Balrog, Flame of Udûn"
    );
    let s = play(&dead, P0, &UNSUMMON, vec![obj(balrog)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &THE_BALROG_FLAME_OF_UDUN).is_some());
}

/// Bilbo's Ring: "During your turn, equipped creature has hexproof and can't
/// be blocked."; attacking alone draws a card and costs 1 life.
#[test]
fn bilbos_ring_hides_its_bearer_on_your_turn() {
    for (active, hidden) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &BILBOS_RING, P0, &BEAR_CUB)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        assert_eq!(s.has_keyword(bear, Keyword::Hexproof), hidden);
        assert_eq!(s.cant_be_blocked(bear), hidden);
    }
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &BILBOS_RING, P0, &BEAR_CUB)
        .library(P0, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(attack(&s, P0, &[bear, giant], P1).stack.is_empty());
    assert!(attack(&s, P0, &[giant], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
}

/// Bilbo's Ring: "Equip Halfling {1}. Equip {4}."
#[test]
fn bilbos_ring_is_cheap_for_a_halfling() {
    let with = |mana| {
        Scenario::new()
            .battlefield(P0, &[BILBOS_RING, BEAR_CUB, SARADOC_MASTER_OF_BUCKLAND])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let equips = |s: &GameState, to: &OracleId| {
        let ring = bf(s, P0, &BILBOS_RING);
        let to = bf(s, P0, to);
        s.abilities_of(ring)
            .iter()
            .enumerate()
            .filter(|(_, a)| mtg_engine::mechanics::equip::is_equip(a))
            .filter_map(|(i, _)| activate(s, P0, ring, i, vec![obj(to)], Payment::from_pool()).ok())
            .map(|s| resolve_top(&s))
            .filter(|s| {
                s.object(to)
                    .is_some_and(|_| s.has_keyword(to, Keyword::Hexproof))
            })
            .count()
    };
    assert_eq!(equips(&with(1), &SARADOC_MASTER_OF_BUCKLAND), 1);
    assert_eq!(equips(&with(3), &BEAR_CUB), 0);
    assert_eq!(equips(&with(4), &BEAR_CUB), 1);
    assert_eq!(equips(&with(4), &SARADOC_MASTER_OF_BUCKLAND), 2);
}

/// Eagle of Deliverance: an indestructible counter on another target creature
/// you control, and a card if its power is 2 or less.
#[test]
fn eagle_of_deliverance_shields_a_creature() {
    for (other, cards) in [(BEAR_CUB, 1), (HILL_GIANT, 0)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[EAGLE_OF_DELIVERANCE])
            .battlefield(P0, &[other.clone(), ORNITHOPTER])
            .battlefield(P1, &[BEAR_CUB])
            .library(P0, &[FOREST])
            .build();
        let target = bf(&s, P0, &other);
        let s = play(&s, P0, &EAGLE_OF_DELIVERANCE, vec![]);
        let s = target_and_resolve(&s, vec![obj(target)]);
        assert!(s.has_keyword(target, Keyword::Indestructible));
        let kind = CounterKind::Named("indestructible".into());
        assert_eq!(s.object(target).unwrap().counter(&kind), 1);
        assert_eq!(s.player(P0).hand.len(), cards, "{other}");
    }
}

/// Minas Tirith Garrison: its power is the number of cards in your hand;
/// attacking, "you may tap any number of untapped Humans you control. Draw a
/// card for each Human tapped this way."
#[test]
fn minas_tirith_garrison_draws_for_each_human_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MINAS_TIRITH_GARRISON, ELITE_VANGUARD, BEAR_CUB])
        .battlefield_tapped(P0, &[WHITE_KNIGHT])
        .hand(P0, &[OPT, SHOCK])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let garrison = bf(&s, P0, &MINAS_TIRITH_GARRISON);
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    assert_eq!(pt(&s, garrison), (2, 5));
    let s = resolve_top(&attack(&s, P0, &[garrison], P1));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::TapAnyNumber { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![vanguard]),
        other => panic!("{other:?}"),
    }
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![vanguard]);
    assert!(s.object(vanguard).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(pt(&s, garrison), (3, 5));
}

/// Warg Rider: menace, for your other Orcs and Goblins too; at the beginning
/// of combat on your turn, amass Orcs 2.
#[test]
fn warg_rider_amasses_orcs_with_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[WARG_RIDER, GOBLIN_PIKER, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let menace = |s: &GameState, id| s.has_keyword(id, Keyword::Menace);
    assert!(menace(&s, bf(&s, P0, &WARG_RIDER)));
    assert!(menace(&s, bf(&s, P0, &GOBLIN_PIKER)));
    assert!(!menace(&s, bf(&s, P0, &BEAR_CUB)));
    assert!(!menace(&s, bf(&s, P1, &GOBLIN_PIKER)));
    let s = resolve_top(&to_combat_trigger(&s));
    let army = named(&s, P0, "Orc Army Token")[0];
    assert_eq!(pt(&s, army), (2, 2));
    assert!(menace(&s, army));
}

/// Riders of the Mark: affinity for Humans; at your end step, having
/// attacked, it returns to its owner's hand and leaves Human Soldiers equal
/// to its toughness.
#[test]
fn riders_of_the_mark_leave_soldiers_behind() {
    // Affinity for Humans: {6}{R} less two.
    let with = |mana| {
        Scenario::new()
            .hand(P0, &[RIDERS_OF_THE_MARK])
            .battlefield(P0, &[ELITE_VANGUARD, ELITE_VANGUARD, BEAR_CUB])
            .battlefield(P1, &[ELITE_VANGUARD])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let go = |s: &GameState| try_cast(s, P0, &RIDERS_OF_THE_MARK, vec![], Payment::from_pool());
    assert!(go(&with(4)).is_err());
    assert!(go(&with(5)).is_ok());

    let at_combat = |extra: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[RIDERS_OF_THE_MARK])
            .battlefield(P0, extra)
            .hand(P0, &[UNSUMMON])
            .step(Step::DeclareAttackers)
            .build();
        let riders = bf(&s, P0, &RIDERS_OF_THE_MARK);
        assert!(s.has_keyword(riders, Keyword::Trample) && s.has_keyword(riders, Keyword::Haste));
        s
    };
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    let soldiers = |s: &GameState| named(s, P0, "Human Soldier Token").len();
    // It didn't attack.
    assert!(end(&at_combat(&[])).stack.is_empty());
    // Its toughness as it last existed on the battlefield: 4 + 1.
    let s = at_combat(&[GLORIOUS_ANTHEM]);
    let riders = bf(&s, P0, &RIDERS_OF_THE_MARK);
    let s = resolve_top(&end(&attack(&s, P0, &[riders], P1)));
    assert!(s.find_in_hand(P0, &RIDERS_OF_THE_MARK).is_some());
    assert_eq!(soldiers(&s), 5);
    // Ruling: returned by something else first, it leaves nobody.
    let s = Scenario::new()
        .battlefield(P0, &[RIDERS_OF_THE_MARK, ISLAND])
        .hand(P0, &[UNSUMMON])
        .step(Step::DeclareAttackers)
        .build();
    let riders = bf(&s, P0, &RIDERS_OF_THE_MARK);
    let island = bf(&s, P0, &ISLAND);
    let s = end(&attack(&s, P0, &[riders], P1));
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![obj(riders)],
        Payment::tap(&[island]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &RIDERS_OF_THE_MARK).is_some());
    assert_eq!(soldiers(&s), 0);
}

/// Mirkwood Channeler: "At the beginning of combat on your turn, target Elf
/// you control gains trample and gets +X/+X until end of turn, where X is the
/// number of Forests you control."
#[test]
fn mirkwood_channeler_grows_an_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_CHANNELER, LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .battlefield(P1, &[LLANOWAR_ELVES, FOREST])
        .build();
    let s = to_combat_trigger(&s);
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(bf(&s, P0, &BEAR_CUB)).is_err());
    assert!(pick(bf(&s, P1, &LLANOWAR_ELVES)).is_err());
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_top(&pick(elves).unwrap());
    assert_eq!(pt(&s, elves), (3, 3));
    assert!(s.has_keyword(elves, Keyword::Trample));
}

/// Éowyn, Shieldmaiden: "At the beginning of combat on your turn, if another
/// Human entered the battlefield under your control this turn, create two 2/2
/// red Human Knight creature tokens with trample and haste. Then if you
/// control six or more Humans, draw a card."
#[test]
fn eowyn_shieldmaiden_rides_when_another_human_came() {
    let with = |humans: usize, hand: &OracleId| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[EOWYN_SHIELDMAIDEN])
            .battlefield(P0, &vec![ELITE_VANGUARD; humans])
            .battlefield(P1, &[ELITE_VANGUARD])
            .hand(P0, std::slice::from_ref(hand))
            .unknown_library(P0, 3)
            .build()
    };
    let to_combat = |s: &GameState| advance_until(s, |s| s.turn.step == Step::BeginningOfCombat);
    // Éowyn, a Human that entered and the two Knights: four.
    let s = to_combat(&play(
        &with(0, &ELITE_VANGUARD),
        P0,
        &ELITE_VANGUARD,
        vec![],
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let knights = named(&s, P0, "Human Knight Token");
    assert_eq!(knights.len(), 2);
    for k in knights {
        assert_eq!(pt(&s, k), (2, 2));
        assert!(s.has_keyword(k, Keyword::Trample) && s.has_keyword(k, Keyword::Haste));
    }
    assert!(s.player(P0).hand.is_empty());
    // Six.
    let s = play(&with(2, &ELITE_VANGUARD), P0, &ELITE_VANGUARD, vec![]);
    assert_eq!(resolve_top(&to_combat(&s)).player(P0).hand.len(), 1);
    // A creature that isn't a Human, or none; Éowyn herself doesn't count.
    let s = play(&with(6, &BEAR_CUB), P0, &BEAR_CUB, vec![]);
    assert!(to_combat(&s).stack.is_empty());
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EOWYN_SHIELDMAIDEN])
        .build();
    let s = play(&s, P0, &EOWYN_SHIELDMAIDEN, vec![]);
    assert!(to_combat(&s).stack.is_empty());
}

/// Gandalf, Westward Voyager: a spell with mana value 5 or greater reveals
/// the opponent's top card; if they share a card type, you copy the spell and
/// the opponent draws, otherwise you draw.
#[test]
fn gandalf_westward_voyager_copies_big_spells() {
    let with = |spell: &OracleId, top: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[GANDALF_WESTWARD_VOYAGER])
            .hand(P0, std::slice::from_ref(spell))
            .unknown_library(P0, 3)
            .library(P1, top)
            .build()
    };
    let go = |s: &GameState, spell: &OracleId, targets| {
        cast(s, P0, spell, targets, Payment::from_pool())
    };
    // A permanent spell's copy becomes a token.
    let s = resolve_top(&go(&with(&SERRA_ANGEL, &[BEAR_CUB]), &SERRA_ANGEL, vec![]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.player(P0).hand.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(named(&s, P0, "Serra Angel").len(), 2);
    // No shared card type, or no card to reveal: you draw.
    for top in [&[FOREST][..], &[]] {
        let s = resolve_top(&go(&with(&SERRA_ANGEL, top), &SERRA_ANGEL, vec![]));
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P1).library.len(), top.len());
        assert_eq!(named(&resolve_stack(&s), P0, "Serra Angel").len(), 1);
    }
    // The copy may get a new target.
    let s = with(&LAVA_AXE, &[DIVINATION, FOREST]);
    let s = resolve_top(&go(&s, &LAVA_AXE, vec![Target::Player(P1)]));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(resolve_stack(&s).player(P1).life, 10);
    // Mana value 4: no trigger.
    let s = go(&with(&HILL_GIANT, &[BEAR_CUB]), &HILL_GIANT, vec![]);
    assert_eq!(s.stack.len(), 1);
}

/// Fires of Mount Doom: "When Fires of Mount Doom enters, it deals 2 damage
/// to target creature an opponent controls. Destroy all Equipment attached to
/// that creature."
#[test]
fn fires_of_mount_doom_burns_a_creature_and_its_equipment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FIRES_OF_MOUNT_DOOM])
        .battlefield(P1, &[HILL_GIANT, BONESPLITTER])
        .attached(P1, &VULSHOK_MORNINGSTAR, P1, &HILL_GIANT)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FIRES_OF_MOUNT_DOOM, vec![]);
    let s = target_and_resolve(&s, vec![obj(giant)]);
    assert_eq!(s.object(giant).map(|o| o.damage), Some(2));
    assert!(s.find_in_graveyard(P1, &VULSHOK_MORNINGSTAR).is_some());
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_some());
}

/// Fires of Mount Doom: "{2}{R}: Exile the top card of your library. You may
/// play that card this turn. When you play a card this way, Fires of Mount
/// Doom deals 2 damage to each player."
#[test]
fn fires_of_mount_doom_hurts_each_player_when_the_card_is_played() {
    let with = |top: OracleId| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[FIRES_OF_MOUNT_DOOM])
            .hand(P0, &[SOL_RING, FOREST])
            .library(P0, &[top, ORNITHOPTER, OPT])
            .unknown_library(P1, 3)
            .build()
    };
    let go = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &FIRES_OF_MOUNT_DOOM, "Exile the top", vec![]).unwrap())
    };
    let lives = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    // A spell.
    let s = go(&with(BEAR_CUB));
    let bear = exiled(&s, &BEAR_CUB);
    let other = resolve_stack(&play(&s, P0, &SOL_RING, vec![]));
    assert_eq!(lives(&other), (20, 20), "another card");
    let s = cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(lives(&s), (18, 18));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // A land.
    let s = go(&with(ISLAND));
    let hand_land = resolve_stack(&play_land(&s, P0, &FOREST));
    assert_eq!(lives(&hand_land), (20, 20));
    let island = exiled(&s, &ISLAND);
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert_eq!(lives(&resolve_stack(&s)), (18, 18));
    // Two activations: each card played is 2 damage once.
    let s = go(&go(&with(BEAR_CUB)));
    let bear = exiled(&s, &BEAR_CUB);
    let s = resolve_stack(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    assert_eq!(lives(&s), (18, 18));
    let bird = exiled(&s, &ORNITHOPTER);
    let s = resolve_stack(&cast_from(&s, P0, bird, vec![], Payment::from_pool()).unwrap());
    assert_eq!(lives(&s), (16, 16));
    // Not played this turn: it can't be any more, and nobody is hurt.
    let s = go(&with(BEAR_CUB));
    let bear = exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
    assert_eq!(lives(&s), (20, 20));
}
