//! What can't be targeted (rule 115.1, 601.2c): abilities a player has
//! (shroud 702.18a, hexproof from a quality 702.11d, protection from a name
//! 702.16b-e), "can't be the target of [filter] spells [or abilities]",
//! targeting as though there were no hexproof (702.11e), and "can't be
//! countered [by filter spells] this turn" from an effect (101.2).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn can_target(
    s: &GameState,
    chooser: PlayerId,
    card: &OracleId,
    spec: TargetSpec,
    t: Target,
) -> bool {
    let spell = s.find_in_hand(chooser, card).unwrap();
    s.legal_targets(&spec, chooser, Some(spell)).contains(&t)
}

#[test]
fn a_player_with_shroud_cant_be_targeted_even_by_themselves() {
    // Rule 702.18a: "you have shroud" stops every spell and ability.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[IVORY_MASK])
        .hand(P0, &[LAVA_SPIKE])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LAVA_SPIKE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[TRUE_BELIEVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn a_player_with_hexproof_from_a_color_resists_only_that_color() {
    // Rule 702.11d: Veil of Summer gives its caster and their permanents
    // hexproof from blue and from black; red spells still target them.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VEIL_OF_SUMMER])
        .hand(P1, &[DURESS, LAVA_SPIKE, HEARTLESS_ACT, SHOCK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &VEIL_OF_SUMMER, vec![], Payment::from_pool());
    let s = resolve_top(&s);

    let you = Target::Player(P0);
    assert!(!can_target(&s, P1, &DURESS, TargetSpec::opponent(), you));
    assert!(can_target(&s, P1, &LAVA_SPIKE, TargetSpec::player(), you));
    assert!(!can_target(
        &s,
        P1,
        &HEARTLESS_ACT,
        TargetSpec::creature(),
        Target::Object(bear)
    ));
    assert!(can_target(
        &s,
        P1,
        &SHOCK,
        TargetSpec::creature(),
        Target::Object(bear)
    ));
}

#[test]
fn hexproof_from_a_color_on_a_player_ends_with_the_turn() {
    // Rules 514.2 / 611.2a: the ability lasts until end of turn.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[VEIL_OF_SUMMER])
        .hand(P1, &[DURESS])
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P0, &VEIL_OF_SUMMER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P1));
    assert!(can_target(
        &s,
        P1,
        &DURESS,
        TargetSpec::opponent(),
        Target::Player(P0)
    ));
}

#[test]
fn protection_from_a_name_stops_targeting_by_that_name_only() {
    // Rule 702.16b: Runed Halo naming Lightning Bolt.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[RUNED_HALO])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let s = cast(&s, P0, &RUNED_HALO, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = name(&s, P0, "Lightning Bolt");

    let you = Target::Player(P0);
    assert!(!can_target(
        &s,
        P1,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        you
    ));
    assert!(can_target(&s, P1, &SHOCK, TargetSpec::any_target(), you));
}

#[test]
fn protection_from_a_name_stops_an_aura_with_that_name_enchanting_the_player() {
    // Rules 702.16b-c: an Aura spell with the name can't target the player.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[RUNED_HALO])
        .hand(P1, &[CURSE_OF_DEATHS_HOLD])
        .build();
    let s = cast(&s, P0, &RUNED_HALO, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = name(&s, P0, "Curse of Death's Hold");
    let spec = TargetSpec::player();
    assert!(!can_target(
        &s,
        P1,
        &CURSE_OF_DEATHS_HOLD,
        spec.clone(),
        Target::Player(P0)
    ));
    assert!(can_target(
        &s,
        P1,
        &CURSE_OF_DEATHS_HOLD,
        spec,
        Target::Player(P1)
    ));
}

#[test]
fn protection_from_a_name_prevents_damage_from_a_source_with_that_name() {
    // Rule 702.16e: combat damage from a creature with the chosen name is
    // prevented, other damage isn't.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[RUNED_HALO])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = cast(&s, P0, &RUNED_HALO, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = name(&s, P0, "Bear Cub");
    let s = advance_until(
        &s,
        |s| matches!(s.pending, Some(Decision::DeclareAttackers { player }) if player == P1),
    );
    let s = attack(&s, P1, &[bear, elves], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);

    assert_eq!(s.player(P0).life, 19, "only the Elves' damage is dealt");
}

#[test]
fn cant_be_the_target_of_spells_of_a_color_leaves_abilities_alone() {
    // Rules 115.1 / 601.2c: Karplusan Strider can't be the target of blue
    // or black spells; a red spell and a black ability still can.
    let s = Scenario::new()
        .battlefield(P0, &[KARPLUSAN_STRIDER])
        .hand(P1, &[HEARTLESS_ACT, SHOCK])
        .build();
    let strider = Target::Object(s.find_on_battlefield(P0, &KARPLUSAN_STRIDER).unwrap());
    assert!(!can_target(
        &s,
        P1,
        &HEARTLESS_ACT,
        TargetSpec::creature(),
        strider
    ));
    assert!(can_target(&s, P1, &SHOCK, TargetSpec::creature(), strider));
}

#[test]
fn cant_be_the_target_of_spells_holds_against_its_controller_too() {
    // Unlike hexproof (702.11b), Dense Foliage stops its controller's
    // spells; abilities still target.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[DENSE_FOLIAGE, BEAR_CUB, FANATICAL_FIREBRAND])
        .hand(P0, &[SHOCK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let firebrand = s.find_on_battlefield(P0, &FANATICAL_FIREBRAND).unwrap();
    let ping = ability_index(&s, firebrand, "damage to any target");
    assert!(
        activate(
            &s,
            P0,
            firebrand,
            ping,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_ok()
    );
}

#[test]
fn cant_be_the_target_of_abilities_from_sources_of_a_color() {
    // Gaea's Revenge: nongreen spells and abilities from nongreen sources.
    let s = Scenario::new()
        .battlefield(P0, &[GAEAS_REVENGE])
        .battlefield(P1, &[FANATICAL_FIREBRAND])
        .build();
    let revenge = s.find_on_battlefield(P0, &GAEAS_REVENGE).unwrap();
    let firebrand = s.find_on_battlefield(P1, &FANATICAL_FIREBRAND).unwrap();
    let spec = TargetSpec::any_target();
    assert!(
        !s.legal_targets(&spec, P1, Some(firebrand))
            .contains(&Target::Object(revenge))
    );
}

#[test]
fn cards_in_graveyards_cant_be_targeted() {
    // Ground Seal: no spell or ability targets a card in a graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[GROUND_SEAL])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[LAVA_SPIKE])
        .build();
    let card = s.player(P1).graveyard[0];
    let spec = TargetSpec::object(ObjectFilter::card_in_graveyard());
    assert!(!can_target(
        &s,
        P0,
        &LAVA_SPIKE,
        spec.clone(),
        Target::Object(card)
    ));
    let seal = s.find_on_battlefield(P0, &GROUND_SEAL).unwrap();
    assert!(
        !s.legal_targets(&spec, P0, Some(seal))
            .contains(&Target::Object(card))
    );
}

#[test]
fn spells_cant_be_countered_by_a_color_this_turn() {
    // Rule 101.2: Autumn's Veil stops blue counterspells this turn; its
    // creatures can't be the targets of blue or black spells.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AUTUMNS_VEIL, LAVA_SPIKE])
        .hand(P1, &[CANCEL, HEARTLESS_ACT])
        .build();
    let bear = Target::Object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let s = cast(&s, P0, &AUTUMNS_VEIL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(!can_target(
        &s,
        P1,
        &HEARTLESS_ACT,
        TargetSpec::creature(),
        bear
    ));
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spike = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 17, "Lava Spike resolved");
}

#[test]
fn spells_you_control_cant_be_countered_this_turn() {
    // Rule 101.2: Veil of Summer's "can't be countered this turn".
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[VEIL_OF_SUMMER, LAVA_SPIKE])
        .hand(P1, &[CANCEL])
        .build();
    let s = cast(&s, P0, &VEIL_OF_SUMMER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spike = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn hexproof_can_be_ignored_until_end_of_turn() {
    // Rule 702.11e: after Detection Tower, its controller targets a player
    // with hexproof and creatures with hexproof.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[DETECTION_TOWER])
        .battlefield(P1, &[CRYSTAL_BARRICADE, GIGANTIC_BIG_BEAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = Target::Object(s.find_on_battlefield(P1, &GIGANTIC_BIG_BEAR).unwrap());
    let you = Target::Player(P1);
    assert!(!can_target(
        &s,
        P0,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        you
    ));
    assert!(!can_target(
        &s,
        P0,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        bear
    ));
    let tower = s.find_on_battlefield(P0, &DETECTION_TOWER).unwrap();
    let index = ability_index(&s, tower, "as though they didn't have hexproof");
    let s = activate(&s, P0, tower, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);

    assert!(can_target(
        &s,
        P0,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        you
    ));
    assert!(can_target(
        &s,
        P0,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        bear
    ));
}

/// Rules 115.1 / 611.2c / 608.2h: "target creature can't be the target of
/// spells or abilities your opponents control this turn" (Vines of
/// Vastwood): the restriction is about the creature chosen as the spell
/// resolves, fixed then, and the opponents are the caster's: the caster's
/// opponent can't target it but can target another creature, and the
/// caster still can.
#[test]
fn rule_611_2c_a_granted_targeting_restriction_stays_on_the_chosen_creature() {
    let vines = CardDefinition::instant(OracleId::new("test-vines"), "Vines", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantBeTargeted {
            filter: ObjectFilter::creature().with(Predicate::IsTarget(0)),
            spells: Some(ObjectFilter::spell().opponent_controls()),
            abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
        })]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .card_in_hand(P0, vines)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Vines").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    let bolt = |p| {
        can_target(
            &s,
            p,
            &LIGHTNING_BOLT,
            TargetSpec::any_target(),
            Target::Object(bear),
        )
    };
    assert!(!bolt(P1), "the caster's opponent can't target it");
    assert!(bolt(P0), "the caster can");
    assert!(can_target(
        &s,
        P1,
        &LIGHTNING_BOLT,
        TargetSpec::any_target(),
        Target::Object(lions)
    ));
}

/// A 1/1 of `subtype` with "while an opponent is choosing targets ..., that
/// player must choose at least one Flagbearer on the battlefield if able".
fn bearer(name: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", &["Flagbearer"], 1, 1).with_ability(
        Ability::Static(StaticAbility::MustTargetIfAble {
            players: Who::Opponent,
            what: ObjectFilter::permanent().subtype("Flagbearer"),
        }),
    )
}

/// P0 holds a "{0}" instant with `targets` that does nothing.
fn holding(sc: Scenario, targets: Vec<TargetSpec>) -> (GameState, ObjectId) {
    let spell = CardDefinition::instant(OracleId::new("test-spell"), "Test Spell", "{0}")
        .spell(targets, Effect::Sequence(vec![]));
    let s = sc.card_in_hand(P0, spell).build();
    let card = *s.player(P0).hand.last().unwrap();
    (s, card)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Target {
    Target::Object(s.find_on_battlefield_named(p, name).unwrap())
}

fn casts(s: &GameState, card: ObjectId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::cast(P0, card).targets(targets).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Rule 601.2c: an opponent's spell must target a Flagbearer if it can, any
/// player's; its controller's own needn't; a spell that can't target one
/// targets anything.
#[test]
fn a_spell_must_target_a_flagbearer_if_able() {
    let base = || {
        Scenario::new()
            .permanent(P1, bearer("Bearer"))
            .permanent(P0, bearer("Ours"))
            .battlefield(P1, &[GRIZZLY_BEARS])
    };
    let (s, card) = holding(base(), vec![TargetSpec::any_target()]);
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let (theirs, ours) = (named(&s, P1, "Bearer"), named(&s, P0, "Ours"));
    assert!(!casts(&s, card, vec![bears]));
    assert!(!casts(&s, card, vec![Target::Player(P1)]));
    assert!(casts(&s, card, vec![theirs]));
    assert!(casts(&s, card, vec![ours]));
    // What a client is offered, and the cast the queries propose.
    let options = queries::target_options(&s, P0, &queries::TargetQuery::spell(card)).unwrap();
    let legal = &options[0].legal;
    assert_eq!(legal.len(), 2);
    assert!(legal.contains(&theirs) && legal.contains(&ours));
    assert_eq!(
        options[0].must_include_label.as_deref(),
        Some("at least one Flagbearer permanent")
    );
    assert!(queries::can_cast(&s, card, false, None));

    // "Target player" can't be one.
    let (s, card) = holding(base(), vec![TargetSpec::player()]);
    assert!(casts(&s, card, vec![Target::Player(P1)]));
    // Only P0 has one: P0's own spells are free.
    let (s, card) = holding(
        Scenario::new()
            .permanent(P0, bearer("Ours"))
            .battlefield(P1, &[GRIZZLY_BEARS]),
        vec![TargetSpec::creature()],
    );
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    assert!(casts(&s, card, vec![bears]));
    // One with shroud can't be chosen, so another creature may be.
    let (s, card) = holding(
        Scenario::new()
            .permanent(P1, bearer("Bearer").with_keywords(&[Keyword::Shroud]))
            .battlefield(P1, &[GRIZZLY_BEARS]),
        vec![TargetSpec::creature()],
    );
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    assert!(casts(&s, card, vec![bears]));
}

/// Rule 601.2c: one of several targets is enough; the number of targets is
/// announced first, so nobody has to choose more; and the other targets
/// change when a Flagbearer is legal only with others.
#[test]
fn one_flagbearer_among_several_targets() {
    let base = || {
        Scenario::new()
            .permanent(P1, bearer("Bearer"))
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[BEAR_CUB])
    };
    let object =
        |s: &GameState, p, c: &OracleId| Target::Object(s.find_on_battlefield(p, c).unwrap());
    let two = || vec![TargetSpec::creature(), TargetSpec::creature()];
    let (s, card) = holding(base(), two());
    let (bears, cub) = (object(&s, P1, &GRIZZLY_BEARS), object(&s, P0, &BEAR_CUB));
    let flag = named(&s, P1, "Bearer");
    assert!(!casts(&s, card, vec![bears, cub]));
    assert!(casts(&s, card, vec![bears, flag]));
    assert!(casts(&s, card, vec![flag, cub]));
    let options = queries::target_options(&s, P0, &queries::TargetQuery::spell(card)).unwrap();
    assert_eq!(options[0].legal.len(), 3, "the second can still be it");
    assert_eq!(options[0].must_include, vec![flag]);
    let query = queries::TargetQuery::spell(card).chosen(vec![bears]);
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options[1].legal, vec![flag], "now only the second can");
    let query = queries::TargetQuery::spell(card).chosen(vec![flag]);
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert!(options[1].must_include.is_empty());
    assert!(queries::can_cast(&s, card, false, None));

    // "Up to one target creature": none is fine, one must be it.
    let (s, card) = holding(base(), vec![TargetSpec::creature().optional()]);
    let bears = object(&s, P1, &GRIZZLY_BEARS);
    assert!(casts(&s, card, vec![]));
    assert!(!casts(&s, card, vec![bears]));

    // "Target creature you control and target creature": each on its own.
    let (s, card) = holding(
        base(),
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().separate_word(),
        ],
    );
    let (bears, cub) = (object(&s, P1, &GRIZZLY_BEARS), object(&s, P0, &BEAR_CUB));
    assert!(!casts(&s, card, vec![cub, bears]));
    assert!(casts(&s, card, vec![cub, named(&s, P1, "Bearer")]));

    // "Target player and target creature that player controls": the
    // Flagbearer is legal only with another player.
    let (s, card) = holding(
        base(),
        vec![
            TargetSpec::player(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target(0)),
        ],
    );
    let cub = object(&s, P0, &BEAR_CUB);
    let flag = named(&s, P1, "Bearer");
    assert!(!casts(&s, card, vec![Target::Player(P0), cub]));
    assert!(casts(&s, card, vec![Target::Player(P1), flag]));
}

/// Rule 602.2b: activated abilities too, but not triggered ones; and a
/// divided effect needs one share on it.
#[test]
fn abilities_and_divided_effects_and_flagbearers() {
    let ping = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Target(0),
        amount: Amount::Fixed(1),
    };
    let pinger = CardDefinition::creature(OracleId::new("pinger"), "Pinger", "{0}", &["Elf"], 1, 1)
        .with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], ping()).with_text("ping"),
        )
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            ping(),
        ));
    let s = Scenario::new()
        .permanent(P1, bearer("Bearer"))
        .permanent(P0, pinger.clone())
        .card_in_hand(P0, pinger)
        .build();
    let source = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let i = ability_index(&s, source, "ping");
    let ping_at = |t| activate(&s, P0, source, i, vec![t], Payment::default());
    assert!(ping_at(Target::Player(P1)).is_err());
    assert!(ping_at(named(&s, P1, "Bearer")).is_ok());
    let query = queries::TargetQuery::ability(source, i);
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options[0].legal, vec![named(&s, P1, "Bearer")]);

    let card = s.player(P0).hand[0];
    let s = resolve_top(&act(&s, GameAction::cast(P0, card).build()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);

    let (s, card) = holding(
        Scenario::new().permanent(P1, bearer("Bearer")),
        vec![TargetSpec::any_target().divided(3).up_to(Amount::Fixed(3))],
    );
    let (face, flag) = (Target::Player(P1), named(&s, P1, "Bearer"));
    assert!(!casts(&s, card, vec![face, face, face]));
    assert!(casts(&s, card, vec![face, face, flag]));
    assert!(casts(&s, card, vec![flag, flag, flag]));
}

/// Rules 609.4 / 702.18a: "until end of turn, this creature can be the
/// target of spells and abilities controlled by target player as though it
/// didn't have shroud": that player alone, this creature alone.
#[test]
fn rule_702_18a_shroud_ignored_by_one_player() {
    let willow = |name: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &["Avatar"], 4, 4)
            .with_keywords(&[Keyword::Shroud])
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::default())],
                vec![TargetSpec::player()],
                Effect::GrantPlayerAbilities {
                    player: PlayerRef::Target(0),
                    abilities: vec![Ability::Static(StaticAbility::TargetAsThoughNoShroud {
                        objects: ObjectFilter::them(),
                    })],
                    about: Some(Objects::This),
                },
            ))
    };
    let s = Scenario::new()
        .permanent(P0, willow("Open"))
        .permanent(P0, willow("Shut"))
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .build();
    let open = s.find_on_battlefield_named(P0, "Open").unwrap();
    let shut = s.find_on_battlefield_named(P0, "Shut").unwrap();
    let ok =
        |s: &GameState, p, id| can_target(s, p, &SHOCK, TargetSpec::creature(), Target::Object(id));
    assert!(!ok(&s, P1, open));
    let targets = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, open, 1, targets, Payment::default()).unwrap());
    assert!(ok(&s, P1, open));
    assert!(!ok(&s, P0, open), "only the player named");
    assert!(!ok(&s, P1, shut), "only that creature");
    let next = advance_until(&s, |s| s.turn.number > 1);
    assert!(!ok(&next, P1, open), "until end of turn");
}

/// Rules 115.1 / 700.2: "can't be the target of spells that can target only
/// Walls or of abilities that can target only Walls": a modal spell with a
/// mode that can target something else isn't one of them.
#[test]
fn a_permanent_can_be_kept_from_spells_that_target_only_its_subtype() {
    let shade = CardDefinition::creature(
        OracleId::new("test-shade-wall"),
        "Shade Wall",
        "{0}",
        &["Wall"],
        0,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::CantBeTargetedByWhatTargetsOnly {
            filter: ObjectFilter::attached_self(),
            subtype: "Wall".into(),
        },
    ));
    let wall = || TargetSpec::object(ObjectFilter::permanent().subtype("Wall"));
    let spell = |name: &str| CardDefinition::instant(OracleId::new(name), name, "{0}");
    let s = Scenario::new()
        .permanent(P1, shade)
        .card_in_hand(
            P0,
            spell("Only Walls").spell(vec![wall()], Effect::Destroy(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            spell("Any Creature").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            spell("Wall Or Not").modal(vec![
                (vec![wall()], Effect::Destroy(Objects::Target(0))),
                (vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
            ]),
        )
        .build();
    let it = s.find_on_battlefield_named(P1, "Shade Wall").unwrap();
    let cast = |name: &str, mode: Option<usize>| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let action = GameAction::cast(P0, card).targets(vec![Target::Object(it)]);
        let action = match mode {
            Some(m) => action.mode(m),
            None => action,
        };
        apply(
            &s,
            action.payment(Payment::from_pool()).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!cast("Only Walls", None));
    assert!(cast("Any Creature", None));
    assert!(
        cast("Wall Or Not", Some(0)),
        "it could have targeted another"
    );
}

/// Rule 115.1: "target spell that isn't the target of an ability from
/// another creature named Artisan".
#[test]
fn a_spell_can_be_one_no_other_artisans_ability_targets() {
    let artisan = || {
        CardDefinition::creature(
            OracleId::new("test-artisan"),
            "Artisan",
            "{0}",
            &["Goblin"],
            1,
            1,
        )
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::spell().except(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::TargetOfAbilityFrom(
                    Box::new(ObjectFilter::creature().other().named("Artisan")),
                )),
            ))],
            Effect::gain_life(1),
        ))
    };
    let s = Scenario::new()
        .permanent(P0, artisan())
        .permanent(P0, artisan())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let artisans: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| face_name(&s, *id) == "Artisan")
        .collect();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = Target::Object(spell_at(&s, 0));
    let s = activate(&s, P0, artisans[0], 0, vec![bolt], Payment::default()).unwrap();
    assert!(activate(&s, P0, artisans[1], 0, vec![bolt], Payment::default()).is_err());
    let s = resolve_top(&s);
    assert!(activate(&s, P0, artisans[1], 0, vec![bolt], Payment::default()).is_ok());
}

/// Rules 115.1a, 115.1c-d: "players and permanents can't be the targets of
/// spells or activated abilities": either is refused, for everyone, while a
/// triggered ability may still target them.
#[test]
fn not_the_targets_of_spells_or_activated_abilities() {
    let peace = CardDefinition::enchantment(OracleId::new("test-peace"), "Peace", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::NotTargetedBySpellsOrActivatedAbilities {
                what: ObjectFilter::permanent(),
                players: Some(Who::Any),
            },
        ));
    let ping = || Effect::damage(1, DamageTo::Target(0));
    let any = || vec![TargetSpec::any_target()];
    let pinger = CardDefinition::creature(OracleId::new("test-pinger"), "Pinger", "{0}", &[], 1, 1)
        .with_ability(Ability::activated(vec![], any(), ping()))
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            any(),
            ping(),
        ));
    let bolt =
        CardDefinition::instant(OracleId::new("test-bolt"), "Bolt", "{0}").spell(any(), ping());
    let s = Scenario::new()
        .permanent(P1, peace)
        .permanent(P0, pinger)
        .card_in_hand(P0, bolt)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let bolt = s.find_in_hand_named(P0, "Bolt").unwrap();
    for target in [
        Target::Player(P0),
        Target::Player(P1),
        Target::Object(pinger),
    ] {
        assert!(cast_from(&s, P0, bolt, vec![target], Payment::default()).is_err());
        assert!(activate(&s, P0, pinger, 0, vec![target], Payment::default()).is_err());
    }
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let offered = &queries::target_options(&s, P0, &queries::TargetQuery::pending()).unwrap()[0];
    assert!(offered.legal.contains(&Target::Player(P1)));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

/// Rules 202.3e / 601.2a-c: as its targets are chosen a spell is on the stack
/// with its X announced, so protection from a mana value counts it; what
/// clients are offered agrees.
#[test]
fn protection_from_a_mana_value_counts_the_x_announced() {
    let warded = |name: &str, from: ObjectFilter| {
        CardDefinition::artifact(OracleId::new(name), name, "{0}")
            .with_ability(Ability::ProtectionFrom(from))
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let tap = CardDefinition::instant(OracleId::new("test-x"), "Test X", "{X}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Tap(Objects::Target(0)),
    );
    for (name, from, legal) in [
        (
            "Small",
            any().max_mana_value(3),
            [false, false, false, true, true],
        ),
        (
            "Big",
            any().min_mana_value(3),
            [true, true, false, false, false],
        ),
    ] {
        let s = Scenario::new()
            .permanent(P0, warded(name, from))
            .card_in_hand(P0, tap.clone())
            .mana(P0, ManaType::Red, 5)
            .build();
        let warded = s.find_on_battlefield_named(P0, name).unwrap();
        let target = Target::Object(warded);
        let card = s.find_in_hand_named(P0, "Test X").unwrap();
        for (x, legal) in (0..).zip(legal) {
            let action = GameAction::cast(P0, card)
                .targets(vec![target])
                .x(x)
                .payment(Payment::from_pool())
                .build();
            let done = apply(&s, action, &ApplyFlags::NONE);
            assert_eq!(done.is_ok(), legal, "{name}, X = {x}");
            if let Ok(s) = done {
                assert!(resolve_top(&s).object(warded).unwrap().tapped);
            }
            let query = queries::TargetQuery::spell(card).x(Some(x));
            let offered = queries::target_options(&s, P0, &query).unwrap();
            assert_eq!(offered[0].legal.contains(&target), legal, "{name}, X = {x}");
        }
        let action = queries::cast_action(&s, card, false, None)
            .unwrap_or_else(|| panic!("{name}: castable"));
        act(&s, action);
    }
}
