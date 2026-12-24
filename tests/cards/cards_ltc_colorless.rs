//! Tales of Middle-earth Commander: the colourless artifacts and Equipment.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Hithlain Rope: each ability works for its activator, then the opponent
/// has the Rope.
#[test]
fn hithlain_rope_passes_to_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HITHLAIN_ROPE])
        .library(P0, &[SHOCK, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rope = bf(&s, P0, &HITHLAIN_ROPE);
    let drawn = use_ability(&s, P0, &HITHLAIN_ROPE, "Draw a card", vec![]).unwrap();
    let drawn = resolve_top(&drawn);
    assert!(drawn.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(bf(&drawn, P1, &HITHLAIN_ROPE), rope);
    let found = use_ability(&s, P0, &HITHLAIN_ROPE, "Search your library", vec![]).unwrap();
    let found = resolve_top(&found);
    let forest = find_in_library(&found, P0, &FOREST).unwrap();
    let found = choose(&found, P0, vec![forest]);
    let land = bf(&found, P0, &FOREST);
    assert!(found.object(land).unwrap().tapped);
    assert_eq!(bf(&found, P1, &HITHLAIN_ROPE), rope);
}

/// Hithlain Rope can't be sacrificed, for a cost or to an effect.
#[test]
fn hithlain_rope_cant_be_sacrificed() {
    let eat = CardDefinition::artifact(OracleId::new("test-eater"), "Test Eater", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                vec![],
                Effect::draw(1),
            )
            .with_text("Sacrifice an artifact: Draw a card."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[HITHLAIN_ROPE, SOL_RING])
        .permanent(P0, eat)
        .library(P0, &[FOREST])
        .build();
    let eater = s.find_on_battlefield_named(P0, "Test Eater").unwrap();
    let i = ability_index(&s, eater, "Sacrifice an artifact");
    let go = |card: &OracleId| activate(&s, P0, eater, i, vec![], sacrificing(bf(&s, P0, card)));
    assert!(go(&HITHLAIN_ROPE).is_err());
    go(&SOL_RING).unwrap();
}

/// Lothlórien Blade: the attacking creature deals its power to a creature
/// the defending player controls.
#[test]
fn lothlorien_blade_strikes_a_defenders_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &LOTHLORIEN_BLADE, P0, &HILL_GIANT)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &GRIZZLY_BEARS));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[giant], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(angel)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Lothlórien Blade: equip Elf {2}, equip {5} for anyone else.
#[test]
fn lothlorien_blade_equips_elves_for_less() {
    let sc = |mana| {
        Scenario::new()
            .battlefield(P0, &[LOTHLORIEN_BLADE, ELVISH_WARRIOR, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let equip = |s: &GameState, for_elves: bool, host: &OracleId| {
        let blade = bf(s, P0, &LOTHLORIEN_BLADE);
        let host = bf(s, P0, host);
        let i = s
            .abilities_of(blade)
            .iter()
            .position(|a| match a {
                Ability::EquipQuality { .. } => for_elves,
                Ability::Equip(_) => !for_elves,
                _ => false,
            })
            .unwrap();
        let s = activate(s, P0, blade, i, vec![obj(host)], pool())?;
        assert_eq!(
            resolve_top(&s).object(blade).unwrap().attached_to,
            Some(host)
        );
        Ok::<_, InvalidAction>(())
    };
    let two = sc(2);
    equip(&two, true, &ELVISH_WARRIOR).unwrap();
    assert!(equip(&two, true, &GRIZZLY_BEARS).is_err());
    assert!(equip(&two, false, &GRIZZLY_BEARS).is_err());
    equip(&sc(5), false, &GRIZZLY_BEARS).unwrap();
}

/// Relic of Sauron: two mana in any combination of blue, black and red.
#[test]
fn relic_of_sauron_adds_two_mana() {
    let s = Scenario::new().battlefield(P0, &[RELIC_OF_SAURON]).build();
    let relic = bf(&s, P0, &RELIC_OF_SAURON);
    let tap = |mana: Vec<ManaType>| {
        activate(
            &s,
            P0,
            relic,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: relic,
                    ability: 0,
                    mana,
                }],
                ..Payment::default()
            },
        )
    };
    let t = tap(vec![ManaType::Blue, ManaType::Red]).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 1);
    let t = tap(vec![ManaType::Black, ManaType::Black]).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Black), 2);
    assert!(tap(vec![ManaType::Blue, ManaType::Green]).is_err());
}

/// Relic of Sauron: {3}, {T}: draw two, then discard one.
#[test]
fn relic_of_sauron_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_OF_SAURON])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = use_ability(&s, P0, &RELIC_OF_SAURON, "Draw two cards", vec![]).unwrap();
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Andúril, Narsil Reforged: one +1/+1 counter on each creature you control,
/// two with the city's blessing (ten permanents, kept once had).
#[test]
fn anduril_narsil_reforged_rallies_your_creatures() {
    // The Equipment, three creatures and the lands: nine or ten permanents.
    for (lands, counters) in [(5, 1), (6, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
            .battlefield(P0, &vec![FOREST; lands])
            .attached(P0, &ANDURIL_NARSIL_REFORGED, P0, &GRIZZLY_BEARS)
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let id = |c: &OracleId| bf(&s, P0, c);
        let (bears, lions) = (id(&GRIZZLY_BEARS), id(&SAVANNAH_LIONS));
        let s = to_declare_attackers(&s);
        assert!(attack(&s, P0, &[lions], P1).stack.is_empty());
        let s = resolve_stack(&attack(&s, P0, &[bears], P1));
        for c in s.creatures_controlled_by(P0) {
            assert_eq!(plus_ones(&s, c), counters);
        }
        assert_eq!(plus_ones(&s, bf(&s, P1, &SERRA_ANGEL)), 0);
    }
}

/// The position after P0's Bears, carrying the Battle-Mace, attack P1.
fn mace_attack(theirs: &[OracleId], life: u32) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &NAZGUL_BATTLE_MACE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, theirs)
        .life(P1, life as i32)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    attack(&s, P0, &[bears], P1)
}

/// Nazgûl Battle-Mace: annihilator 1, and the sacrificed permanent is yours
/// unless its controller pays 3 life.
#[test]
fn nazgul_battle_mace_takes_what_annihilator_eats() {
    let s = resolve_top(&mace_attack(&[SERRA_ANGEL, FOREST], 20));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose(&s, P1, vec![angel]);
    let s = resolve_top(&s);
    let kept = resolve_stack(&pay(&s, P1, Some(pool())));
    assert_eq!(kept.player(P1).life, 17);
    assert!(kept.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let taken = resolve_stack(&pay(&s, P1, None));
    assert_eq!(taken.player(P1).life, 20);
    assert!(taken.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Nazgûl Battle-Mace: a player with 2 life can't pay 3; a token is
/// sacrificed without a trigger.
#[test]
fn nazgul_battle_mace_with_a_poor_opponent_or_a_token() {
    let s = resolve_stack(&mace_attack(&[SERRA_ANGEL], 2));
    let paying = GameAction::PayCost {
        player: P1,
        payment: Some(pool()),
    };
    assert!(apply(&s, paying, &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&pay(&s, P1, None));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &NAZGUL_BATTLE_MACE, P0, &GRIZZLY_BEARS)
        .permanent(
            P1,
            CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
        )
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1));
    assert!(s.creatures_controlled_by(P1).is_empty());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Nazgûl Battle-Mace: your own sacrifices don't trigger it, and a card gone
/// from the graveyard isn't put onto the battlefield, though the 3 life is
/// still asked for (ruling).
#[test]
fn nazgul_battle_mace_needs_the_card_where_it_went() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &NAZGUL_BATTLE_MACE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[INNOCENT_BLOOD, CREMATE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &INNOCENT_BLOOD, vec![]);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.stack.len(), 1, "for the Lions alone");
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CREMATE, vec![obj(lions)], pool()));
    let s = resolve_top(&s);
    let s = resolve_stack(&pay(&s, P1, None));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    exiled(&s, &SAVANNAH_LIONS);
}

/// Nazgûl Battle-Mace: a card that Rest in Peace exiled instead is still put
/// onto the battlefield (ruling), and an Aura goes on something its new
/// controller chooses.
#[test]
fn nazgul_battle_mace_finds_the_card_in_exile_and_places_an_aura() {
    let eaten = |theirs: OracleId, extra: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &NAZGUL_BATTLE_MACE, P0, &GRIZZLY_BEARS)
            .battlefield(P0, extra);
        let s = if theirs == PACIFISM {
            s.battlefield(P0, &[HILL_GIANT])
                .attached(P1, &PACIFISM, P0, &HILL_GIANT)
        } else {
            s.battlefield(P1, std::slice::from_ref(&theirs))
        };
        let s = s.build();
        let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
        let s = resolve_top(&resolve_top(&s));
        pay(&s, P1, None)
    };
    let s = eaten(SAVANNAH_LIONS, &[REST_IN_PEACE]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    let s = eaten(PACIFISM, &[]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    let pacifism = s.object(bf(&s, P0, &PACIFISM)).unwrap();
    assert_eq!(pacifism.attached_to, Some(giant));
}
