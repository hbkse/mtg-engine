//! Kamigawa: Neon Dynasty, white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cloudsteel Kirin: a 3/2 flier on its own; attached, the equipped
/// creature has flying and "You can't lose the game and your opponents
/// can't win the game."
#[test]
fn cloudsteel_kirin_keeps_you_in_the_game_while_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CLOUDSTEEL_KIRIN, P0, &BEAR_CUB)
        .life(P0, 0)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let kirin = s.find_on_battlefield(P0, &CLOUDSTEEL_KIRIN).unwrap();
    assert!(!s.is_creature(kirin));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.player(P0).in_game());

    // On its own it's only a flier: at 0 life you lose.
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSTEEL_KIRIN])
        .life(P0, 0)
        .build();
    let kirin = s.find_on_battlefield(P0, &CLOUDSTEEL_KIRIN).unwrap();
    assert!(s.has_keyword(kirin, Keyword::Flying));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(!s.player(P0).in_game());
}

/// Cloudsteel Kirin: reconfigure {5} attaches it to another creature you
/// control.
#[test]
fn cloudsteel_kirin_reconfigures_onto_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSTEEL_KIRIN, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let kirin = s.find_on_battlefield(P0, &CLOUDSTEEL_KIRIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, kirin, "Reconfigure");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kirin,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(kirin).unwrap().attached_to, Some(bear));
    assert!(!s.is_creature(kirin));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Lion Sash: "{W}: Exile target card from a graveyard. If it was a
/// permanent card, put a +1/+1 counter on this permanent." The equipped
/// creature gets +1/+1 for each of those counters.
#[test]
fn lion_sash_grows_from_permanent_cards_and_pumps_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LION_SASH, BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sash = s.find_on_battlefield(P0, &LION_SASH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let exile = ability_index(&s, sash, "Exile target card");
    let pay_w = || Payment::from_pool();
    let s =
        resolve_top(&activate(&s, P0, sash, exile, vec![Target::Object(bears)], pay_w()).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(sash), Some(2), "a creature card: a counter");
    let s =
        resolve_top(&activate(&s, P0, sash, exile, vec![Target::Object(bolt)], pay_w()).unwrap());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.power(sash), Some(2), "an instant: no counter");
    let (bear_power, bear_toughness) = (s.power(bear).unwrap(), s.toughness(bear).unwrap());
    let reconfigure = ability_index(&s, sash, "Reconfigure");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sash,
            reconfigure,
            vec![Target::Object(bear)],
            pay_w(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(bear_power + 1));
    assert_eq!(s.toughness(bear), Some(bear_toughness + 1));
}

/// March of Otherworldly Light: "Exile target artifact, creature, or
/// enchantment with mana value X or less", {2} less for each white card
/// exiled from hand.
#[test]
fn march_of_otherworldly_light_exiles_a_permanent_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_OTHERWORLDLY_LIGHT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let march = s.find_in_hand(P0, &MARCH_OF_OTHERWORLDLY_LIGHT).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast = |target: ObjectId, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, march)
                .targets(vec![Target::Object(target)])
                .x(x)
                .payment(Payment {
                    additional: vec![AdditionalCost::Exile(lions)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(bears, 1).is_err(), "mana value 2 is more than X");
    // {3}{W} less {2}.
    let s = resolve_top(&cast(bears, 3).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Intercessor's Arrest: the enchanted permanent can't attack, block or
/// crew Vehicles, and only its mana abilities can be activated.
#[test]
fn intercessors_arrest_stops_attacking_crewing_and_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_PYROMANCER, MOBILIZER_MECH, BEAR_CUB])
        .attached(P1, &INTERCESSORS_ARREST, P0, &PRODIGAL_PYROMANCER)
        .attached(P1, &INTERCESSORS_ARREST, P0, &BEAR_CUB)
        .step(Step::DeclareAttackers)
        .build();
    let pyromancer = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mech = s.find_on_battlefield(P0, &MOBILIZER_MECH).unwrap();
    let declare = |who: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: who,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(cub).is_err(), "can't attack");
    let ping = ability_index(&s, pyromancer, "damage");
    assert!(
        activate(
            &s,
            P0,
            pyromancer,
            ping,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    let crew = ability_index(&s, mech, "Crew");
    let tapping = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, mech, crew, vec![], tapping(vec![cub, pyromancer])).is_err());
}

// ----- "Attacks alone" Samurai and Warriors --------------------------------

/// Ancestral Katana: a Samurai or Warrior attacking alone lets its
/// controller pay {1}; when they do, the Equipment attaches to it (+2/+1).
#[test]
fn ancestral_katana_attaches_when_you_pay() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANCESTRAL_KATANA, ELVISH_WARRIOR])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let katana = s.find_on_battlefield(P0, &ANCESTRAL_KATANA).unwrap();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let (power, toughness) = (s.power(warrior).unwrap(), s.toughness(warrior).unwrap());
    let s = attack(&s, P0, &[warrior], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.object(katana).unwrap().attached_to, Some(warrior));
    assert_eq!(s.power(warrior), Some(power + 2));
    assert_eq!(s.toughness(warrior), Some(toughness + 1));
}

/// Ancestral Katana: declining the payment leaves it unattached.
#[test]
fn ancestral_katana_stays_put_when_you_decline() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANCESTRAL_KATANA, ELVISH_WARRIOR])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let katana = s.find_on_battlefield(P0, &ANCESTRAL_KATANA).unwrap();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let s = attack(&s, P0, &[warrior], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
    assert_eq!(s.object(katana).unwrap().attached_to, None);
}

/// Ancestral Katana: no trigger when two creatures attack, or when the
/// lone attacker is neither a Samurai nor a Warrior.
#[test]
fn ancestral_katana_needs_a_samurai_or_warrior_attacking_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANCESTRAL_KATANA, ELVISH_WARRIOR, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let both = attack(&s, P0, &[warrior, bear], P1);
    assert!(both.stack.is_empty());
    let bear_alone = attack(&s, P0, &[bear], P1);
    assert!(bear_alone.stack.is_empty());
}

/// Eiganjo Exemplar: whenever a Samurai or Warrior you control attacks
/// alone, it gets +1/+1 (here itself, a Samurai).
#[test]
fn eiganjo_exemplar_pumps_a_lone_samurai_or_warrior() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EIGANJO_EXEMPLAR, ELVISH_WARRIOR])
        .build();
    let exemplar = s.find_on_battlefield(P0, &EIGANJO_EXEMPLAR).unwrap();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    assert_eq!(
        (s.power(exemplar), s.toughness(exemplar)),
        (Some(2), Some(1))
    );
    let (power, toughness) = (s.power(warrior).unwrap(), s.toughness(warrior).unwrap());
    let alone = resolve_top(&attack(&s, P0, &[warrior], P1));
    assert_eq!(alone.power(warrior), Some(power + 1));
    assert_eq!(alone.toughness(warrior), Some(toughness + 1));
    assert_eq!(alone.power(exemplar), Some(2), "only the attacker");
    let alone = resolve_top(&attack(&s, P0, &[exemplar], P1));
    assert_eq!(
        (alone.power(exemplar), alone.toughness(exemplar)),
        (Some(3), Some(2))
    );
    let together = attack(&s, P0, &[exemplar, warrior], P1);
    assert!(together.stack.is_empty());
}

/// Eiganjo Exemplar: a lone attacker that isn't a Samurai or Warrior
/// doesn't trigger it.
#[test]
fn eiganjo_exemplar_ignores_other_lone_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EIGANJO_EXEMPLAR, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
}

/// Imperial Subduer: when a Samurai or Warrior you control attacks alone,
/// tap target creature you don't control (not your own).
#[test]
fn imperial_subduer_taps_a_creature_when_one_attacks_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMPERIAL_SUBDUER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let subduer = s.find_on_battlefield(P0, &IMPERIAL_SUBDUER).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[subduer], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.object(theirs).unwrap().tapped);
    assert!(!s.object(mine).unwrap().tapped);
}

/// Imperial Subduer: it doesn't trigger when it attacks with another
/// creature.
#[test]
fn imperial_subduer_needs_to_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMPERIAL_SUBDUER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let subduer = s.find_on_battlefield(P0, &IMPERIAL_SUBDUER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[subduer, bear], P1);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- Ao, the Dawn Sky -------------------------------------------------------

/// Kills Ao with P0's own Doom Blade (Ao is white) and gets to the point
/// where its death trigger asks for a mode.
fn ao_dies(s: &Scenario) -> GameState {
    let s = s.clone().build();
    let ao = s.find_on_battlefield(P0, &AO_THE_DAWN_SKY).unwrap();
    let s = cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(ao)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &AO_THE_DAWN_SKY).is_none());
    s
}

fn ao_position() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[AO_THE_DAWN_SKY])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
}

/// Ao: 5/4 flying, vigilance.
#[test]
fn ao_is_a_flying_vigilant_dragon_spirit() {
    let s = ao_position().build();
    let ao = s.find_on_battlefield(P0, &AO_THE_DAWN_SKY).unwrap();
    assert!(s.has_keyword(ao, Keyword::Flying));
    assert!(s.has_keyword(ao, Keyword::Vigilance));
    assert_eq!((s.power(ao), s.toughness(ao)), (Some(5), Some(4)));
}

/// Ao, first mode: look at the top seven; any number of nonland permanent
/// cards with total mana value 4 or less go onto the battlefield, the rest
/// to the bottom.
#[test]
fn ao_dying_puts_cheap_permanents_from_the_top_seven_onto_the_battlefield() {
    let s = ao_dies(&ao_position().library(
        P0,
        &[
            GRIZZLY_BEARS,
            SERRA_ANGEL,
            FOREST,
            ORNITHOPTER,
            BEAR_CUB,
            ISLAND,
            MOUNTAIN,
            SWAMP,
        ],
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let ornithopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    // Total mana value 7 (Serra Angel) is too much; a land isn't a choice.
    for bad in [vec![bears, angel], vec![forest], vec![bears, cub, angel]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: bad
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![bears, ornithopter, cub]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    // The seven looked at minus three put onto the battlefield, plus the
    // card beneath them: Serra Angel, Forest, Island and Mountain went to
    // the bottom; Swamp (the eighth card) is the top.
    assert_eq!(s.player(P0).library.len(), 5);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Swamp");
}

/// Ao, first mode: putting nothing onto the battlefield is allowed.
#[test]
fn ao_dying_may_put_nothing_onto_the_battlefield() {
    let s = ao_dies(&ao_position().library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND]));
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Ao, second mode: two +1/+1 counters on each creature or Vehicle you
/// control (a noncreature Vehicle too), not on the opponent's or on other
/// permanents.
#[test]
fn ao_dying_puts_counters_on_creatures_and_vehicles_you_control() {
    let s = ao_dies(
        &ao_position()
            .battlefield(P0, &[BEAR_CUB, DRAGONFLY_SUIT, SOL_RING])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    );
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    let counters = |card: &OracleId, p: PlayerId| {
        let id = s.find_on_battlefield(p, card).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&BEAR_CUB, P0), 2);
    assert_eq!(counters(&DRAGONFLY_SUIT, P0), 2);
    assert_eq!(counters(&SOL_RING, P0), 0);
    assert_eq!(counters(&GRIZZLY_BEARS, P1), 0);
}

// ----- Banishing Slash --------------------------------------------------------

fn banishing_slash(s: &GameState, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &BANISHING_SLASH,
        targets,
        Payment::from_pool(),
    ))
}

fn slash_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[BANISHING_SLASH])
        .mana(P0, ManaType::White, 2)
}

fn samurai_tokens(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Samurai Token")
        .count()
}

/// Banishing Slash: destroys an artifact, an enchantment or a tapped
/// creature; with an artifact and an enchantment of yours, a 2/2 vigilant
/// Samurai follows.
#[test]
fn banishing_slash_destroys_and_makes_a_samurai_with_an_artifact_and_an_enchantment() {
    for victim in [ORNITHOPTER, GOLDEN_TAIL_DISCIPLE] {
        let s = slash_position()
            .battlefield(P0, &[SOL_RING, GOLDEN_TAIL_DISCIPLE])
            .battlefield(P1, std::slice::from_ref(&victim))
            .build();
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let s = banishing_slash(&s, vec![Target::Object(target)]);
        assert!(s.find_on_battlefield(P1, &victim).is_none());
        assert_eq!(samurai_tokens(&s), 1);
        let samurai = s
            .permanents()
            .find(|o| o.card.name == "Samurai Token")
            .unwrap()
            .id;
        assert!(s.has_keyword(samurai, Keyword::Vigilance));
        assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(2), Some(2)));
    }
}

/// Banishing Slash: a tapped creature is a legal target, an untapped one
/// isn't.
#[test]
fn banishing_slash_hits_only_tapped_creatures() {
    let s = slash_position()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let untapped = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let tapped = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BANISHING_SLASH,
            vec![Target::Object(untapped)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = banishing_slash(&s, vec![Target::Object(tapped)]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(samurai_tokens(&s), 0, "no artifact and enchantment");
}

/// Banishing Slash: without an artifact or without an enchantment of
/// yours there's no Samurai; with no target (up to one) the Samurai is
/// still made when you have both.
#[test]
fn banishing_slash_needs_both_types_and_works_with_no_target() {
    let s = slash_position()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let target = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = banishing_slash(&s, vec![Target::Object(target)]);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(samurai_tokens(&s), 0, "only an artifact");

    let s = slash_position()
        .battlefield(P0, &[GOLDEN_TAIL_DISCIPLE])
        .build();
    let s = banishing_slash(&s, vec![]);
    assert_eq!(samurai_tokens(&s), 0, "only an enchantment");

    let s = slash_position()
        .battlefield(P0, &[SOL_RING, GOLDEN_TAIL_DISCIPLE])
        .build();
    let s = banishing_slash(&s, vec![]);
    assert_eq!(samurai_tokens(&s), 1);
}

// ----- Befriending the Moths --------------------------------------------------

/// Befriending the Moths I: target creature you control gets +1/+1 and
/// flying until end of turn (illegal: the opponent's creature).
#[test]
fn befriending_the_moths_chapter_one_pumps_and_grants_flying() {
    let s = Scenario::new()
        .hand(P0, &[BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let (power, toughness) = (s.power(bear).unwrap(), s.toughness(bear).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(power + 1));
    assert_eq!(s.toughness(bear), Some(toughness + 1));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Befriending the Moths II: the same again on the next lore counter.
#[test]
fn befriending_the_moths_chapter_two_does_it_again() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH, BEAR_CUB])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Befriending the Moths III: the Saga is exiled and returns transformed as
/// the 2/4 flying Imperial Moth.
#[test]
fn befriending_the_moths_becomes_imperial_moth() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH])
        .counters(
            P0,
            &BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let moth = s
        .find_on_battlefield(P0, &BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH)
        .unwrap();
    assert_eq!(face_name(&s, moth), "Imperial Moth");
    assert!(s.is_creature(moth));
    assert!(s.has_keyword(moth, Keyword::Flying));
    assert_eq!((s.power(moth), s.toughness(moth)), (Some(2), Some(4)));
}

// ----- Blade-Blizzard Kitsune -------------------------------------------------

/// Blade-Blizzard Kitsune: ninjutsu {3}{W} swaps in for an unblocked
/// attacker, and its double strike deals 2 damage twice.
#[test]
fn blade_blizzard_kitsune_ninjutsus_in_and_strikes_twice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[BLADE_BLIZZARD_KITSUNE])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let kitsune = s.find_in_hand(P0, &BLADE_BLIZZARD_KITSUNE).unwrap();
    let plains: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Plains")
        .collect();
    let index = ability_index(&s, kitsune, "Ninjutsu");
    let s = activate(
        &s,
        P0,
        kitsune,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&plains)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let kitsune = s.find_on_battlefield(P0, &BLADE_BLIZZARD_KITSUNE).unwrap();
    assert_eq!(
        s.object(kitsune).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert!(s.has_keyword(kitsune, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
}

// ----- Born to Drive ----------------------------------------------------------

/// Born to Drive: an enchanted creature gets +1/+1 for each creature and/or
/// Vehicle you control (a noncreature Vehicle counts once, the opponent's
/// creatures don't).
#[test]
fn born_to_drive_counts_your_creatures_and_vehicles() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, DRAGONFLY_SUIT])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &BORN_TO_DRIVE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let base = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let base_bear = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Two creatures and a Vehicle: +3/+3.
    assert_eq!(s.power(bear), Some(base.power(base_bear).unwrap() + 3));
    assert_eq!(
        s.toughness(bear),
        Some(base.toughness(base_bear).unwrap() + 3)
    );
}

/// Born to Drive: enchanting a noncreature Vehicle does nothing until it's
/// a creature (crewed); then it counts itself too.
#[test]
fn born_to_drive_on_a_vehicle_works_only_while_it_is_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONFLY_SUIT, BEAR_CUB])
        .attached(P0, &BORN_TO_DRIVE, P0, &DRAGONFLY_SUIT)
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(suit));
    assert_eq!(s.characteristics(suit).unwrap().power, Some(3));
    let i = ability_index(&s, suit, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            suit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    // The Vehicle and the Bear: +2/+2 on a 3/2.
    assert_eq!((s.power(suit), s.toughness(suit)), (Some(5), Some(4)));
}

/// Born to Drive: it enchants an artifact or creature only.
#[test]
fn born_to_drive_enchants_an_artifact_or_creature() {
    let s = Scenario::new()
        .hand(P0, &[BORN_TO_DRIVE])
        .battlefield(P0, &[BEAR_CUB, SOL_RING, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let land = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BORN_TO_DRIVE,
            vec![Target::Object(land)],
            Payment::from_pool()
        )
        .is_err()
    );
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BORN_TO_DRIVE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &BORN_TO_DRIVE).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(ring));
}

/// Born to Drive, channel: {2}{W}, discard it: two 1/1 Pilots that crew
/// Vehicles as though their power were 2 greater.
#[test]
fn born_to_drive_channel_makes_two_pilots() {
    let s = Scenario::new()
        .hand(P0, &[BORN_TO_DRIVE])
        .battlefield(P0, &[DRAGONFLY_SUIT])
        .mana(P0, ManaType::White, 3)
        .build();
    let aura = s.find_in_hand(P0, &BORN_TO_DRIVE).unwrap();
    let i = ability_index(&s, aura, "Channel");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &BORN_TO_DRIVE).is_some());
    let pilots: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Pilot Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(pilots.len(), 2);
    assert_eq!(s.power(pilots[0]), Some(1));
}

// ----- Brilliant Restoration --------------------------------------------------

/// Brilliant Restoration: every artifact and enchantment card in your
/// graveyard returns; other cards and the opponent's graveyard stay.
#[test]
fn brilliant_restoration_returns_your_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[BRILLIANT_RESTORATION])
        .graveyard(P0, &[SOL_RING, GOLDEN_TAIL_DISCIPLE, BEAR_CUB, SHOCK])
        .graveyard(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRILLIANT_RESTORATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &GOLDEN_TAIL_DISCIPLE).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
}

// ----- Dragonfly Suit ---------------------------------------------------------

/// Dragonfly Suit: a noncreature Vehicle that crew 1 makes a 3/2 flying
/// artifact creature.
#[test]
fn dragonfly_suit_crews_into_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONFLY_SUIT, BEAR_CUB])
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(suit));
    let i = ability_index(&s, suit, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            suit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.is_creature(suit));
    assert!(s.has_keyword(suit, Keyword::Flying));
    assert_eq!((s.power(suit), s.toughness(suit)), (Some(3), Some(2)));
}

// ----- Era of Enlightenment ---------------------------------------------------

/// Era of Enlightenment I: scry 2.
#[test]
fn era_of_enlightenment_chapter_one_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    // The Forest stays on top, the Island went to the bottom after the
    // Mountain.
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names[0], "Forest");
    assert_eq!(names.last().unwrap(), "Island");
}

/// Era of Enlightenment II: you gain 2 life.
#[test]
fn era_of_enlightenment_chapter_two_gains_two_life() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.player(P0).life, 22);
}

/// Era of Enlightenment III: it returns as Hand of Enlightenment, a 2/2
/// first strike Human Monk.
#[test]
fn era_of_enlightenment_becomes_hand_of_enlightenment() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT])
        .counters(
            P0,
            &ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let hand = s
        .find_on_battlefield(P0, &ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT)
        .unwrap();
    assert_eq!(face_name(&s, hand), "Hand of Enlightenment");
    assert!(s.has_keyword(hand, Keyword::FirstStrike));
    assert_eq!((s.power(hand), s.toughness(hand)), (Some(2), Some(2)));
}

// ----- The Fall of Lord Konda -------------------------------------------------

/// The Fall of Lord Konda I: exile target creature an opponent controls
/// with mana value 4 or greater (not a cheaper one, not your own).
#[test]
fn the_fall_of_lord_konda_chapter_one_exiles_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cheap = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA,
        vec![],
        Payment::from_pool(),
    ));
    for illegal in [mine, cheap] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(big)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// The Fall of Lord Konda II: each player gains control of all permanents
/// they own, so a permanent P0 owns that P1 stole comes back (and P1's own
/// stay put).
#[test]
fn the_fall_of_lord_konda_chapter_two_returns_stolen_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = give_away(&s, P0, bear);
    let s = advance_until(&s, |s| s.turn.number >= 3 && !s.stack.is_empty());
    assert_eq!(s.object(bear).map(|o| o.controller), Some(P1));
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(grizzly).unwrap().controller, P1);
}

/// The Fall of Lord Konda III: it returns as Fragment of Konda, a 1/3
/// defender that draws a card when it dies.
#[test]
fn the_fall_of_lord_konda_becomes_fragment_of_konda() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA])
        .counters(
            P0,
            &THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DOOM_BLADE])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let fragment = s
        .find_on_battlefield(P0, &THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA)
        .unwrap();
    assert_eq!(face_name(&s, fragment), "Fragment of Konda");
    assert!(s.has_keyword(fragment, Keyword::Defender));
    assert_eq!(
        (s.power(fragment), s.toughness(fragment)),
        (Some(1), Some(3))
    );
}

// ----- Farewell ---------------------------------------------------------------

fn farewell_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[FAREWELL])
        .battlefield(P0, &[SOL_RING, BEAR_CUB, GOLDEN_TAIL_DISCIPLE])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[DOOM_BLADE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
}

fn farewell(s: &GameState, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, &FAREWELL).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    ))
}

/// Farewell: each mode exiles only its own category.
#[test]
fn farewell_exiles_only_what_the_chosen_modes_name() {
    let s = farewell(&farewell_position().build(), vec![0]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GOLDEN_TAIL_DISCIPLE).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());

    let s = farewell(&farewell_position().build(), vec![2]);
    assert!(s.find_on_battlefield(P0, &GOLDEN_TAIL_DISCIPLE).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    let s = farewell(&farewell_position().build(), vec![3]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    assert!(s.find_in_graveyard(P1, &DOOM_BLADE).is_none());
    assert!(
        s.find_in_graveyard(P0, &FAREWELL).is_some(),
        "it resolves first"
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Farewell: creatures (an artifact creature too) with one mode; all four
/// modes together clear everything.
#[test]
fn farewell_exiles_all_creatures_and_all_four_modes_together() {
    let s = farewell(&farewell_position().build(), vec![1]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &GOLDEN_TAIL_DISCIPLE).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());

    let s = farewell(&farewell_position().build(), vec![0, 1, 2, 3]);
    assert!(s.battlefield.is_empty());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    assert!(s.find_in_graveyard(P1, &DOOM_BLADE).is_none());
}

// ----- Go-Shintai of Shared Purpose -------------------------------------------

fn spirits_of(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Spirit Token")
        .count()
}

/// Go-Shintai of Shared Purpose: at your end step you may pay {1}; if you
/// do, a 1/1 Spirit for each Shrine you control (its own and another;
/// the opponent's Shrine isn't counted).
#[test]
fn go_shintai_of_shared_purpose_makes_a_spirit_for_each_shrine_when_paid() {
    let position = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(
                P0,
                &[
                    GO_SHINTAI_OF_SHARED_PURPOSE,
                    SANCTUM_OF_SHATTERED_HEIGHTS,
                    PLAINS,
                ],
            )
            .battlefield(P1, &[SANCTUM_OF_SHATTERED_HEIGHTS])
            .build()
    };
    let s = position();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert_eq!(spirits_of(&s, P0), 2);
    assert_eq!(spirits_of(&s, P1), 0);
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token")
        .unwrap()
        .id;
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));

    // Declining makes nothing.
    let s = position();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(spirits_of(&s, P0), 0);
}

// ----- Golden-Tail Disciple ---------------------------------------------------

/// Golden-Tail Disciple: a 2/3 lifelink enchantment creature.
#[test]
fn golden_tail_disciple_is_a_lifelink_enchantment_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_TAIL_DISCIPLE])
        .build();
    let disciple = s.find_on_battlefield(P0, &GOLDEN_TAIL_DISCIPLE).unwrap();
    assert!(s.has_keyword(disciple, Keyword::Lifelink));
    assert_eq!(
        (s.power(disciple), s.toughness(disciple)),
        (Some(2), Some(3))
    );
    let types = s.characteristics(disciple).unwrap();
    assert!(types.has_type(CardType::Enchantment));
    assert!(types.has_type(CardType::Creature));
}

// ----- Hotshot Mechanic -------------------------------------------------------

fn neo_test_wagon() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("neo-test-wagon"), "Test Wagon", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(4))
}

/// Hotshot Mechanic: it crews as though its power were 2 greater (4), so it
/// alone crews Crew 4; a plain 2-power creature can't.
#[test]
fn hotshot_mechanic_crews_as_though_its_power_were_two_greater() {
    let s = Scenario::new()
        .permanent(P0, neo_test_wagon())
        .battlefield(P0, &[HOTSHOT_MECHANIC, BEAR_CUB])
        .build();
    let wagon = s.find_on_battlefield_named(P0, "Test Wagon").unwrap();
    let mechanic = s.find_on_battlefield(P0, &HOTSHOT_MECHANIC).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(mechanic), Some(2));
    let i = ability_index(&s, wagon, "Crew");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, wagon, i, vec![], tap(vec![bear])).is_err());
    let s = resolve_top(&activate(&s, P0, wagon, i, vec![], tap(vec![mechanic])).unwrap());
    assert!(s.is_creature(wagon));
}

// ----- Imperial Oath ----------------------------------------------------------

/// Imperial Oath: three 2/2 vigilant Samurai, then scry 3.
#[test]
fn imperial_oath_makes_three_samurai_and_scries_three() {
    let s = Scenario::new()
        .hand(P0, &[IMPERIAL_OATH])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &IMPERIAL_OATH, vec![], Payment::from_pool()));
    assert_eq!(samurai_tokens(&s), 3);
    let samurai = s
        .permanents()
        .find(|o| o.card.name == "Samurai Token")
        .unwrap()
        .id;
    assert!(s.has_keyword(samurai, Keyword::Vigilance));
    assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(2), Some(2)));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "scry 3: {:?}",
        s.pending
    );
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Mountain");
}

// ----- Imperial Recovery Unit -------------------------------------------------

/// Imperial Recovery Unit: when it attacks, return target creature or
/// Vehicle card with mana value 2 or less from your graveyard to your hand.
#[test]
fn imperial_recovery_unit_returns_a_cheap_creature_or_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_RECOVERY_UNIT, BEAR_CUB])
        .graveyard(
            P0,
            &[
                MOBILIZER_MECH,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
                DRAGONFLY_SUIT,
                SOL_RING,
            ],
        )
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let unit = s.find_on_battlefield(P0, &IMPERIAL_RECOVERY_UNIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, unit, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            unit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[unit], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Too expensive (Serra Angel, Dragonfly Suit), not a creature or
    // Vehicle (Sol Ring) or in the opponent's graveyard.
    let illegal = [
        s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap(),
        s.find_in_graveyard(P0, &DRAGONFLY_SUIT).unwrap(),
        s.find_in_graveyard(P0, &SOL_RING).unwrap(),
        s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap(),
    ];
    for id in illegal {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(id)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let mech = s.find_in_graveyard(P0, &MOBILIZER_MECH).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mech)]));
    assert!(s.find_in_hand(P0, &MOBILIZER_MECH).is_some());
}

// ----- Invoke Justice ---------------------------------------------------------

/// Casts Invoke Justice returning `card` with `player` as the target
/// player, ready for the distribution.
fn invoke_justice(s: &GameState, card: ObjectId, player: PlayerId) -> GameState {
    let s = act(
        s,
        GameAction::cast(P0, s.find_in_hand(P0, &INVOKE_JUSTICE).unwrap())
            .targets(vec![Target::Object(card), Target::Player(player)])
            .payment(Payment::from_pool())
            .build(),
    );
    resolve_top(&s)
}

fn invoke_justice_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[INVOKE_JUSTICE])
        .battlefield(P0, &[DRAGONFLY_SUIT])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 1)
}

fn plus_counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Invoke Justice: the permanent card returns, then four +1/+1 counters are
/// distributed among the creatures and/or Vehicles you choose among those
/// the target player (here you) controls, the returned creature included.
#[test]
fn invoke_justice_returns_a_permanent_and_distributes_counters() {
    let s = invoke_justice_position().build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let s = invoke_justice(&s, bears, P0);
    let returned = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::DistributeCounters {
            candidates, count, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a distribution, got {:?}", s.pending);
    };
    assert_eq!(count, 4);
    assert_eq!(candidates.len(), 2, "the Vehicle and the returned creature");
    assert!(candidates.contains(&suit) && candidates.contains(&returned));
    let s = choose(&s, P0, vec![suit, suit, suit, returned]);
    assert_eq!(plus_counters_on(&s, suit), 3);
    assert_eq!(plus_counters_on(&s, returned), 1);
}

/// Invoke Justice: the counters go to the creatures of the player
/// targeted, even the opponent.
#[test]
fn invoke_justice_can_target_the_opponent_for_the_counters() {
    let s = invoke_justice_position().build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = invoke_justice(&s, bears, P1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The only candidate: no choice to make.
    assert!(s.pending.is_none());
    assert_eq!(plus_counters_on(&s, giant), 4);
}

/// Invoke Justice: the card must be a permanent card in your graveyard.
#[test]
fn invoke_justice_needs_a_permanent_card_in_your_graveyard() {
    let s = invoke_justice_position().build();
    for illegal in [
        s.find_in_graveyard(P0, &SHOCK).unwrap(),
        s.find_in_graveyard(P1, &BEAR_CUB).unwrap(),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &INVOKE_JUSTICE,
                vec![Target::Object(illegal), Target::Player(P0)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// Brilliant Restoration: an Aura card returns attached to something its
/// controller chooses (303.4f).
#[test]
fn brilliant_restoration_returns_an_aura_attached_to_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[BRILLIANT_RESTORATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRILLIANT_RESTORATION,
        vec![],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert!(s.object(aura).unwrap().attached_to.is_some());
}

// ----- Kitsune Ace --------------------------------------------------------------

/// A 3/3 Vehicle that is already a creature (so it can attack).
fn neo_attacking_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("neo-test-vehicle"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .also_type(CardType::Creature)
}

/// An artifact that costs {4}.
fn neo_costly_artifact() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("neo-test-costly"), "Costly Gizmo", "{4}")
}

/// Kitsune Ace, first mode: the attacking Vehicle gains first strike.
#[test]
fn kitsune_ace_gives_an_attacking_vehicle_first_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KITSUNE_ACE])
        .permanent(P0, neo_attacking_vehicle())
        .build();
    let vehicle = s.find_on_battlefield_named(P0, "Test Vehicle").unwrap();
    let s = attack(&s, P0, &[vehicle], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = resolve_top(&option(&s, P0, 0));
    assert!(s.has_keyword(vehicle, Keyword::FirstStrike));
}

/// Kitsune Ace, second mode: untap this creature.
#[test]
fn kitsune_ace_untaps_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[KITSUNE_ACE])
        .permanent(P0, neo_attacking_vehicle())
        .build();
    let ace = s.find_on_battlefield(P0, &KITSUNE_ACE).unwrap();
    let vehicle = s.find_on_battlefield_named(P0, "Test Vehicle").unwrap();
    assert!(s.object(ace).unwrap().tapped);
    let s = attack(&s, P0, &[vehicle], P1);
    let s = resolve_top(&option(&s, P0, 1));
    assert!(!s.object(ace).unwrap().tapped);
    assert!(!s.has_keyword(vehicle, Keyword::FirstStrike));
}

/// Kitsune Ace: only a Vehicle attacking triggers it.
#[test]
fn kitsune_ace_ignores_other_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KITSUNE_ACE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- Kyodai, Soul of Kamigawa -------------------------------------------------

/// Kyodai: another permanent gains indestructible for as long as you
/// control Kyodai; it ends when Kyodai leaves.
#[test]
fn kyodai_grants_indestructible_while_you_control_it() {
    let s = Scenario::new()
        .hand(P0, &[KYODAI_SOUL_OF_KAMIGAWA, DOOM_BLADE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KYODAI_SOUL_OF_KAMIGAWA,
        vec![],
        Payment::from_pool(),
    ));
    let kyodai = s.find_on_battlefield(P0, &KYODAI_SOUL_OF_KAMIGAWA).unwrap();
    assert!(s.has_keyword(kyodai, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // "Another": Kyodai itself isn't a choice.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(kyodai)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(kyodai)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &KYODAI_SOUL_OF_KAMIGAWA)
            .is_none()
    );
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

/// Kyodai: {W}{U}{B}{R}{G} gives it +5/+5 until end of turn.
#[test]
fn kyodai_pumps_with_five_colors() {
    let mut b = Scenario::new().battlefield(P0, &[KYODAI_SOUL_OF_KAMIGAWA]);
    for c in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        b = b.mana(P0, c, 1);
    }
    let s = b.build();
    let kyodai = s.find_on_battlefield(P0, &KYODAI_SOUL_OF_KAMIGAWA).unwrap();
    let i = ability_index(&s, kyodai, "+5/+5");
    let s = resolve_top(&activate(&s, P0, kyodai, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(kyodai), s.toughness(kyodai)), (Some(8), Some(8)));
}

// ----- Light the Way ------------------------------------------------------------

/// Light the Way, first mode: a +1/+1 counter on a creature or Vehicle,
/// which untaps.
#[test]
fn light_the_way_counters_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_THE_WAY])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_THE_WAY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(plus_counters_on(&s, bear), 1);
    assert!(!s.object(bear).unwrap().tapped);
}

/// Light the Way, first mode: a Vehicle that isn't a creature is a legal
/// target.
#[test]
fn light_the_way_targets_a_noncreature_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_THE_WAY])
        .battlefield(P0, &[DRAGONFLY_SUIT])
        .mana(P0, ManaType::White, 1)
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_THE_WAY,
        vec![Target::Object(suit)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(plus_counters_on(&s, suit), 1);
}

/// Light the Way, second mode: return a permanent you control to hand (not
/// the opponent's).
#[test]
fn light_the_way_returns_your_permanent() {
    let s = Scenario::new()
        .hand(P0, &[LIGHT_THE_WAY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &LIGHT_THE_WAY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(theirs)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_THE_WAY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

// ----- Lucky Offering -----------------------------------------------------------

/// Lucky Offering: destroys an artifact with mana value 3 or less and gains
/// 3 life; a more expensive artifact isn't a legal target.
#[test]
fn lucky_offering_destroys_a_cheap_artifact() {
    let s = Scenario::new()
        .hand(P0, &[LUCKY_OFFERING])
        .battlefield(P1, &[ORNITHOPTER])
        .permanent(P1, neo_costly_artifact())
        .mana(P0, ManaType::White, 1)
        .build();
    let cheap = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let costly = s.find_on_battlefield_named(P1, "Costly Gizmo").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LUCKY_OFFERING,
            vec![Target::Object(costly)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUCKY_OFFERING,
        vec![Target::Object(cheap)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(s.player(P0).life, 23);
}

// ----- Michiko's Reign of Truth -------------------------------------------------

/// Michiko's Reign of Truth I: +1/+1 for each artifact and/or enchantment
/// you control (the Saga itself is an enchantment).
#[test]
fn michikos_reign_of_truth_chapter_one_pumps_per_artifact_and_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO])
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER, SPIRITED_COMPANION])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    // The Saga, Ornithopter and Spirited Companion.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
}

/// Michiko's Reign of Truth III: it returns transformed as Portrait of
/// Michiko, 0/0 with +1/+1 for each artifact and/or enchantment you control
/// (itself included).
#[test]
fn michikos_reign_of_truth_becomes_portrait_of_michiko() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO, ORNITHOPTER],
        )
        .counters(
            P0,
            &MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let portrait = s
        .find_on_battlefield(P0, &MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO)
        .unwrap();
    assert_eq!(face_name(&s, portrait), "Portrait of Michiko");
    assert!(s.is_creature(portrait));
    assert_eq!(
        (s.power(portrait), s.toughness(portrait)),
        (Some(2), Some(2))
    );
}

// ----- Mothrider Patrol ---------------------------------------------------------

/// Mothrider Patrol: a 1/1 flier; {3}{W}, {T}: tap target creature.
#[test]
fn mothrider_patrol_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOTHRIDER_PATROL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let patrol = s.find_on_battlefield(P0, &MOTHRIDER_PATROL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(patrol, Keyword::Flying));
    let i = ability_index(&s, patrol, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            patrol,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(patrol).unwrap().tapped);
}

// ----- Norika Yamazaki, the Poet ------------------------------------------------

/// Norika: when a Samurai or Warrior attacks alone, you may cast target
/// enchantment card from your graveyard this turn.
#[test]
fn norika_lets_you_cast_an_enchantment_from_your_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NORIKA_YAMAZAKI_THE_POET, PLAINS, PLAINS])
        .graveyard(P0, &[SPIRITED_COMPANION, GRIZZLY_BEARS])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let norika = s
        .find_on_battlefield(P0, &NORIKA_YAMAZAKI_THE_POET)
        .unwrap();
    let companion = s.find_in_graveyard(P0, &SPIRITED_COMPANION).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(norika, Keyword::Vigilance));
    let s = attack(&s, P0, &[norika], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A non-enchantment card isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(companion)]));
    // An enchantment is cast at sorcery speed: in the second main phase.
    let companion = s.find_in_graveyard(P0, &SPIRITED_COMPANION).unwrap();
    assert!(
        cast_from(&s, P0, companion, vec![], Payment::tap(&lands)).is_err(),
        "not during combat"
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let companion = s.find_in_graveyard(P0, &SPIRITED_COMPANION).unwrap();
    let s = resolve_top(&cast_from(&s, P0, companion, vec![], Payment::tap(&lands)).unwrap());
    assert!(s.find_on_battlefield(P0, &SPIRITED_COMPANION).is_some());
}

/// Norika: attacking with another creature doesn't trigger it.
#[test]
fn norika_needs_to_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NORIKA_YAMAZAKI_THE_POET, BEAR_CUB])
        .graveyard(P0, &[SPIRITED_COMPANION])
        .build();
    let norika = s
        .find_on_battlefield(P0, &NORIKA_YAMAZAKI_THE_POET)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[norika, bear], P1);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- Regent's Authority -------------------------------------------------------

/// Regent's Authority: +2/+2 until end of turn on an ordinary creature.
#[test]
fn regents_authority_gives_plus_two_plus_two() {
    let s = Scenario::new()
        .hand(P0, &[REGENTS_AUTHORITY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENTS_AUTHORITY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(plus_counters_on(&s, bear), 0);
}

/// Regent's Authority: an enchantment creature or a legendary creature gets
/// a +1/+1 counter and +1/+1 instead.
#[test]
fn regents_authority_adds_a_counter_to_enchantment_and_legendary_creatures() {
    for card in [SPIRITED_COMPANION, NORIKA_YAMAZAKI_THE_POET] {
        let s = Scenario::new()
            .hand(P0, &[REGENTS_AUTHORITY])
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 1)
            .build();
        let creature = s.find_on_battlefield(P0, &card).unwrap();
        let (power, toughness) = (s.power(creature).unwrap(), s.toughness(creature).unwrap());
        let s = resolve_top(&cast(
            &s,
            P0,
            &REGENTS_AUTHORITY,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        ));
        assert_eq!(plus_counters_on(&s, creature), 1);
        assert_eq!(
            (s.power(creature), s.toughness(creature)),
            (Some(power + 2), Some(toughness + 2))
        );
    }
}

// ----- Repel the Vile -----------------------------------------------------------

/// Repel the Vile, first mode: exile a creature with power 4 or greater (a
/// smaller one isn't a legal target).
#[test]
fn repel_the_vile_exiles_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_VILE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &REPEL_THE_VILE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &REPEL_THE_VILE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        s.exile
            .iter()
            .any(|&o| s.object(o).is_some_and(|o| o.card.name == "Serra Angel"))
    );
}

/// Repel the Vile, second mode: exile an enchantment.
#[test]
fn repel_the_vile_exiles_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_VILE])
        .battlefield(P1, &[SPIRITED_COMPANION])
        .mana(P0, ManaType::White, 4)
        .build();
    let companion = s.find_on_battlefield(P1, &SPIRITED_COMPANION).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &REPEL_THE_VILE,
        vec![Target::Object(companion)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &SPIRITED_COMPANION).is_none());
}

// ----- Selfless Samurai ---------------------------------------------------------

/// Selfless Samurai: attacking alone gives the attacker lifelink; attacking
/// with another creature doesn't trigger it.
#[test]
fn selfless_samurai_grants_lifelink_when_a_samurai_attacks_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SELFLESS_SAMURAI, BEAR_CUB])
        .build();
    let samurai = s.find_on_battlefield(P0, &SELFLESS_SAMURAI).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let together = attack(&s, P0, &[samurai, bear], P1);
    assert!(together.stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[samurai], P1));
    assert!(s.has_keyword(samurai, Keyword::Lifelink));
}

/// Selfless Samurai: sacrifice it to give another creature you control
/// indestructible (not itself).
#[test]
fn selfless_samurai_sacrifices_to_protect_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SELFLESS_SAMURAI, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let samurai = s.find_on_battlefield(P0, &SELFLESS_SAMURAI).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, samurai, "Sacrifice this creature");
    for bad in [samurai, theirs] {
        assert!(
            activate(
                &s,
                P0,
                samurai,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            samurai,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SELFLESS_SAMURAI).is_none());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

// ----- Seven-Tail Mentor --------------------------------------------------------

/// Seven-Tail Mentor: when it enters, a +1/+1 counter on a creature or
/// Vehicle you control (not the opponent's).
#[test]
fn seven_tail_mentor_counters_a_creature_or_vehicle_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SEVEN_TAIL_MENTOR])
        .battlefield(P0, &[DRAGONFLY_SUIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEVEN_TAIL_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(suit)]));
    assert_eq!(plus_counters_on(&s, suit), 1);
}

/// Seven-Tail Mentor: it does it again when it dies.
#[test]
fn seven_tail_mentor_counters_a_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P0, &[SEVEN_TAIL_MENTOR, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mentor = s.find_on_battlefield(P0, &SEVEN_TAIL_MENTOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(mentor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters_on(&s, bear), 1);
}

// ----- Sky-Blessed Samurai ------------------------------------------------------

/// Sky-Blessed Samurai: a 4/4 flier with affinity for enchantments.
#[test]
fn sky_blessed_samurai_costs_less_for_each_enchantment() {
    let position = |mana: u32| {
        Scenario::new()
            .hand(P0, &[SKY_BLESSED_SAMURAI])
            .battlefield(P0, &[SPIRITED_COMPANION, SPIRITED_COMPANION])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    // {6}{W} minus two enchantments: {4}{W}.
    assert!(
        try_cast(
            &position(3),
            P0,
            &SKY_BLESSED_SAMURAI,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &position(4),
        P0,
        &SKY_BLESSED_SAMURAI,
        vec![],
        Payment::from_pool(),
    ));
    let samurai = s.find_on_battlefield(P0, &SKY_BLESSED_SAMURAI).unwrap();
    assert!(s.has_keyword(samurai, Keyword::Flying));
    assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(4), Some(4)));
}

// ----- Spirited Companion -------------------------------------------------------

/// Spirited Companion: when it enters, draw a card.
#[test]
fn spirited_companion_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SPIRITED_COMPANION])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRITED_COMPANION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P0, &SPIRITED_COMPANION).is_some());
}

// ----- Wanderer's Intervention --------------------------------------------------

/// Wanderer's Intervention: 4 damage to an attacking or blocking creature
/// only.
#[test]
fn wanderers_intervention_hits_only_attacking_or_blocking_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[WANDERERS_INTERVENTION])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &WANDERERS_INTERVENTION,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WANDERERS_INTERVENTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

// ----- The Wandering Emperor ----------------------------------------------------

/// The Wandering Emperor: flash, and the turn she enters you may activate
/// her loyalty abilities at instant speed; -2 exiles a tapped creature and
/// gains 2 life.
#[test]
fn the_wandering_emperor_activates_at_instant_speed_the_turn_she_enters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[THE_WANDERING_EMPEROR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let tapped = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let untapped = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_WANDERING_EMPEROR,
        vec![],
        Payment::from_pool(),
    ));
    let emperor = s.find_on_battlefield(P0, &THE_WANDERING_EMPEROR).unwrap();
    let i = ability_index(&s, emperor, "Exile target tapped creature");
    assert!(
        activate(
            &s,
            P0,
            emperor,
            i,
            vec![Target::Object(untapped)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            emperor,
            i,
            vec![Target::Object(tapped)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.object(emperor).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// The Wandering Emperor: a planeswalker that didn't enter this turn is
/// sorcery speed only.
#[test]
fn the_wandering_emperor_is_sorcery_speed_otherwise() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_WANDERING_EMPEROR, BEAR_CUB])
        .build();
    let emperor = s.find_on_battlefield(P0, &THE_WANDERING_EMPEROR).unwrap();
    let i = ability_index(&s, emperor, "Samurai");
    assert!(activate(&s, P0, emperor, i, vec![], Payment::from_pool()).is_err());
}

/// The Wandering Emperor +1: a +1/+1 counter and first strike on up to one
/// target creature.
#[test]
fn the_wandering_emperor_plus_one_counters_and_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WANDERING_EMPEROR, BEAR_CUB])
        .build();
    let emperor = s.find_on_battlefield(P0, &THE_WANDERING_EMPEROR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, emperor, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            emperor,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters_on(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(s.object(emperor).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// The Wandering Emperor +1: with no target it still adds loyalty.
#[test]
fn the_wandering_emperor_plus_one_needs_no_target() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WANDERING_EMPEROR])
        .build();
    let emperor = s.find_on_battlefield(P0, &THE_WANDERING_EMPEROR).unwrap();
    let i = ability_index(&s, emperor, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            emperor,
            i,
            vec![Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(emperor).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// The Wandering Emperor -1: a 2/2 white Samurai with vigilance.
#[test]
fn the_wandering_emperor_minus_one_makes_a_samurai() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WANDERING_EMPEROR])
        .build();
    let emperor = s.find_on_battlefield(P0, &THE_WANDERING_EMPEROR).unwrap();
    let i = ability_index(&s, emperor, "Samurai");
    let s = resolve_top(&activate(&s, P0, emperor, i, vec![], Payment::from_pool()).unwrap());
    let samurai = s.find_on_battlefield_named(P0, "Samurai Token").unwrap();
    assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(2), Some(2)));
    assert!(s.has_keyword(samurai, Keyword::Vigilance));
    assert_eq!(s.object(emperor).unwrap().counter(&CounterKind::Loyalty), 2);
}

// ----- Sunblade Samurai ---------------------------------------------------------

/// Sunblade Samurai: a 4/4 vigilance enchantment creature.
#[test]
fn sunblade_samurai_is_a_vigilant_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[SUNBLADE_SAMURAI]).build();
    let samurai = s.find_on_battlefield(P0, &SUNBLADE_SAMURAI).unwrap();
    assert!(s.has_keyword(samurai, Keyword::Vigilance));
    assert!(s.is_creature(samurai));
    assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(4), Some(4)));
}

/// Sunblade Samurai, channel: {2}, discard it: fetch a basic Plains (not
/// another basic land) into your hand and gain 2 life.
#[test]
fn sunblade_samurai_channel_fetches_a_plains_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SUNBLADE_SAMURAI])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SUNBLADE_SAMURAI).unwrap();
    let i = ability_index(&s, card, "Channel");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SUNBLADE_SAMURAI).is_some());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).life, 22);
}

// ----- Touch the Spirit Realm ---------------------------------------------------

/// Touch the Spirit Realm: when it enters, exile up to one target artifact
/// or creature until it leaves the battlefield.
#[test]
fn touch_the_spirit_realm_exiles_until_it_leaves() {
    for target in [GRIZZLY_BEARS, ORNITHOPTER] {
        let s = Scenario::new()
            .hand(P0, &[TOUCH_THE_SPIRIT_REALM, REPEL_THE_VILE])
            .battlefield(P1, std::slice::from_ref(&target))
            .mana(P0, ManaType::White, 7)
            .build();
        let victim = s.find_on_battlefield(P1, &target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TOUCH_THE_SPIRIT_REALM,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(victim)]));
        assert!(s.find_on_battlefield(P1, &target).is_none());
        // Exile Touch the Spirit Realm itself: the card comes back.
        let touch = s.find_on_battlefield(P0, &TOUCH_THE_SPIRIT_REALM).unwrap();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &REPEL_THE_VILE,
            vec![Target::Object(touch)],
            Payment::from_pool(),
            Some(1),
        ));
        assert!(s.find_on_battlefield(P1, &target).is_some());
    }
}

/// Touch the Spirit Realm: "up to one": it may exile nothing.
#[test]
fn touch_the_spirit_realm_may_have_no_target() {
    let s = Scenario::new()
        .hand(P0, &[TOUCH_THE_SPIRIT_REALM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOUCH_THE_SPIRIT_REALM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &TOUCH_THE_SPIRIT_REALM).is_some());
}

/// Touch the Spirit Realm, channel: exile an artifact or creature; it
/// returns under its owner's control at the beginning of the next end step.
#[test]
fn touch_the_spirit_realm_channel_blinks_until_the_end_step() {
    let s = Scenario::new()
        .hand(P0, &[TOUCH_THE_SPIRIT_REALM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &TOUCH_THE_SPIRIT_REALM).unwrap();
    let i = ability_index(&s, card, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &TOUCH_THE_SPIRIT_REALM).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- When We Were Young -------------------------------------------------------

/// When We Were Young: up to two creatures get +2/+2; with an artifact and
/// an enchantment they also gain lifelink.
#[test]
fn when_we_were_young_pumps_two_creatures_and_grants_lifelink_with_both_types() {
    let position = |extra: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[WHEN_WE_WERE_YOUNG])
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P0, extra)
            .mana(P0, ManaType::White, 4)
            .build()
    };
    for (extra, lifelink) in [
        (vec![ORNITHOPTER, SPIRITED_COMPANION], true),
        (vec![ORNITHOPTER], false),
        (vec![SPIRITED_COMPANION], false),
    ] {
        let s = position(&extra);
        let a = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WHEN_WE_WERE_YOUNG,
            vec![Target::Object(a), Target::Object(b)],
            Payment::from_pool(),
        ));
        assert_eq!((s.power(a), s.power(b)), (Some(4), Some(4)));
        assert_eq!(s.has_keyword(a, Keyword::Lifelink), lifelink);
        assert_eq!(s.has_keyword(b, Keyword::Lifelink), lifelink);
    }
}

// ----- The Restoration of Eiganjo -----------------------------------------------

/// The Restoration of Eiganjo I: search for a basic Plains (not another
/// basic land) and put it into your hand.
#[test]
fn the_restoration_of_eiganjo_chapter_one_fetches_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION])
        .library(P0, &[FOREST, PLAINS, SWAMP])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// A position at the draw step with the Saga at its first lore counter, so
/// chapter II triggers when it gets its second.
fn restoration_chapter_two() -> GameState {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION])
        .hand(P0, &[MOUNTAIN])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, SPIRITED_COMPANION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
}

/// The Restoration of Eiganjo II: discard a card, then return a permanent
/// card with mana value 2 or less from your graveyard, tapped.
#[test]
fn the_restoration_of_eiganjo_chapter_two_discards_to_reanimate() {
    let s = restoration_chapter_two();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Serra Angel's mana value is 5.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// The Restoration of Eiganjo II: declining the discard returns nothing.
#[test]
fn the_restoration_of_eiganjo_chapter_two_may_decline() {
    let s = restoration_chapter_two();
    // An empty choice declines the discard.
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// The Restoration of Eiganjo III: it returns as Architect of Restoration,
/// a 3/4 vigilance Fox Monk.
#[test]
fn the_restoration_of_eiganjo_becomes_architect_of_restoration() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION])
        .counters(
            P0,
            &THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let architect = s
        .find_on_battlefield(P0, &THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION)
        .unwrap();
    assert_eq!(face_name(&s, architect), "Architect of Restoration");
    assert!(s.is_creature(architect));
    assert!(s.has_keyword(architect, Keyword::Vigilance));
    assert_eq!(
        (s.power(architect), s.toughness(architect)),
        (Some(3), Some(4))
    );
}

/// Architect of Restoration: attacking makes a 1/1 colorless Spirit.
#[test]
fn architect_of_restoration_makes_a_spirit_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION])
        .build();
    let architect = s
        .find_on_battlefield(P0, &THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[architect], P1));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
}

/// Architect of Restoration: blocking makes a Spirit too.
#[test]
fn architect_of_restoration_makes_a_spirit_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let architect = s
        .find_on_battlefield(P0, &THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.pending == Some(Decision::declare_blockers(P0)));
    let s = resolve_top(&block(&s, P0, architect, bears));
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_some());
}
