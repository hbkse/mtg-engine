//! Rule 601.2b: the player says which half of each hybrid mana symbol they
//! pay as they announce a spell, before its total cost is determined
//! (601.2f) and before anything but mana pays for part of it (702.51b). So
//! reductions, a least cost, life, convoke, improvise, delve and assist all
//! find the {2}, the {W} or the {C} that was chosen.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// `text` as mana: "GGC" is two green mana and a colorless one.
fn mana(text: &str) -> Vec<ManaType> {
    let kind = |c| Color::from_symbol(c).map_or(ManaType::Colorless, ManaType::from_color);
    text.chars().map(kind).collect()
}

fn spell(cost: &str) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-spell"), "Spell", cost)
        .spell(vec![], Effect::gain_life(1))
}

/// P0 has `card` in hand, this mana, and an enchantment that says `says`.
fn position(says: &[StaticAbility], card: CardDefinition, pool: &str) -> Scenario {
    let law = CardDefinition::enchantment(OracleId::new("test-law"), "Law", "{0}");
    let law = says
        .iter()
        .fold(law, |law, st| law.with_ability(Ability::Static(st.clone())));
    let s = Scenario::new().permanent(P0, law).card_in_hand(P0, card);
    mana(pool)
        .into_iter()
        .fold(s, |s, kind| s.mana(P0, kind, 1))
}

fn cast_for(s: &GameState, x: u32, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let cast = GameAction::cast(P0, card).payment(payment).x(x).build();
    apply(s, cast, &ApplyFlags::default())
}

/// How much of the mana in `pool` pays for a spell with this cost while
/// `says` holds; `None` if it can't be cast with it.
fn paid(says: &[StaticAbility], cost: &str, pool: &str) -> Option<usize> {
    let s = position(says, spell(cost), pool).build();
    let after = cast_for(&s, 0, Payment::from_pool()).ok()?;
    Some(pool.len() - after.player(P0).mana_pool.total() as usize)
}

fn costs_less(amount: u32) -> StaticAbility {
    StaticAbility::CostReduction {
        spells: ObjectFilter::spell(),
        amount,
        per: None,
    }
}

fn costs_less_mana(mana: &str, colored_only: bool) -> StaticAbility {
    StaticAbility::CostReductionMana {
        spells: ObjectFilter::spell(),
        mana: ManaCost::parse(mana).unwrap(),
        per: None,
        colored_only,
    }
}

/// Rules 107.4e, 118.7a: a reduction of generic mana takes from the {2}
/// chosen for a {2/G}, and nothing from the {G}.
#[test]
fn a_reduction_takes_from_the_two_chosen() {
    let less = |n, cost, pool| paid(&[costs_less(n)], cost, pool);
    let three = "{2/G}{2/U}{2/R}";
    // {2}{2}{R}, {G}{U}{2} or {G}{U}{R}, less {1}.
    assert_eq!(less(1, three, "RRRR"), Some(4));
    assert_eq!(less(1, three, "RRR"), None);
    assert_eq!(less(1, three, "GUC"), Some(3));
    assert_eq!(less(1, three, "GUR"), Some(3));
    assert_eq!(less(1, three, "GU"), None);
    // {G}{U}{2} less {2}; {2}{2}{R} less {2}.
    assert_eq!(less(2, three, "GU"), Some(2));
    assert_eq!(less(2, three, "RRR"), Some(3));
    assert_eq!(less(2, three, "RR"), None);
    // {2}{2}{R} less {3}; {2}{2}{2} less {3}.
    assert_eq!(less(3, three, "RR"), Some(2));
    assert_eq!(less(3, three, "CC"), None);
    assert_eq!(less(3, three, "CCC"), Some(3));
    assert_eq!(less(5, three, "C"), Some(1));
    assert_eq!(less(5, three, ""), None);
    for n in [6, 7] {
        assert_eq!(less(n, three, ""), Some(0));
    }
    // The generic mana there is and the {2} chosen are one amount.
    assert_eq!(less(1, "{1}{2/G}", "G"), Some(1));
    assert_eq!(less(1, "{1}{2/G}", "C"), None);
    assert_eq!(less(1, "{1}{2/G}", "CC"), Some(2));
    assert_eq!(less(3, "{1}{2/G}", ""), Some(0));
    // The least mana is spent, unless told: {G}{2} less {2} is {G}.
    assert_eq!(less(2, "{2/G}{2/U}", "GUCC"), Some(1));
}

/// Rule 107.3: and the X chosen is one amount with them.
#[test]
fn a_reduction_takes_from_x_and_the_two_chosen() {
    let cast = |less, pool, x| {
        let s = position(&[costs_less(less)], spell("{X}{2/G}"), pool).build();
        let after = cast_for(&s, x, Payment::from_pool()).ok()?;
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    // {2}{G} or {2}{2}.
    assert_eq!(cast(0, "CCG", 2), Some(3));
    assert_eq!(cast(2, "G", 2), Some(1));
    assert_eq!(cast(2, "C", 2), None);
    assert_eq!(cast(3, "C", 2), Some(1));
    assert_eq!(cast(4, "", 2), Some(0));
    assert_eq!(cast(1, "C", 0), Some(1));
}

/// Rules 118.7b-c: a reduction of {G} takes the {G} chosen for a hybrid
/// symbol, and generic mana only where there's no green mana in the cost.
#[test]
fn a_reduction_of_colored_mana_takes_the_half_chosen() {
    let less = |mana, cost, pool| paid(&[costs_less_mana(mana, false)], cost, pool);
    let only = |mana, cost, pool| paid(&[costs_less_mana(mana, true)], cost, pool);
    for less in [&less as &dyn Fn(_, _, _) -> _, &only] {
        assert_eq!(less("{G}", "{G/W}", ""), Some(0));
        assert_eq!(less("{G}", "{2/G}", ""), Some(0));
        assert_eq!(less("{G}", "{C/G}", ""), Some(0));
        // (A {G/P} is paid with {G} or life, 601.2b.)
        assert_eq!(less("{G}", "{G/P}", ""), Some(0));
        assert_eq!(less("{G}", "{G/W/P}", ""), Some(0));
        assert_eq!(less("{G}", "{G/W}{G/W}", "W"), Some(1));
        assert_eq!(less("{G}", "{G/W}{G/W}", "G"), Some(1));
        assert_eq!(less("{G}", "{G/W}{G/W}", "U"), None);
        assert_eq!(less("{G}", "{G/U}{G/W}", "W"), Some(1));
        assert_eq!(less("{G}", "{G/U}{G/W}", "U"), Some(1));
        assert_eq!(less("{G}", "{2/G}{2/U}", "U"), Some(1));
        assert_eq!(less("{G}", "{2/G}{2/U}", "CC"), Some(2));
        assert_eq!(less("{G}{G}", "{G}{G/W}", ""), Some(0));
        assert_eq!(
            less("{W}{U}{B}{R}{G}", "{2/W}{2/U}{2/B}{2/R}{2/G}", ""),
            Some(0)
        );
        // Either half of a hybrid reduction (118.7e), for either symbol.
        assert_eq!(less("{G/W}", "{G/U}", ""), Some(0));
        assert_eq!(less("{G/W}", "{G}{W}", "G"), Some(1));
        assert_eq!(less("{G/W}", "{G}{W}", "W"), Some(1));
    }
    // No green mana in {U}, nor in {2}.
    assert_eq!(less("{G}", "{2/U}", "C"), Some(1));
    assert_eq!(only("{G}", "{2/U}", "C"), None);
    assert_eq!(only("{G}", "{2/U}", "CC"), Some(2));
    assert_eq!(less("{G}", "{1}{U/W}", "U"), Some(1));
    assert_eq!(only("{G}", "{1}{U/W}", "U"), None);
}

/// Rule 601.2f: "each spell that would cost less than three mana to cast
/// costs three mana to cast", whichever halves are chosen, after every
/// reduction.
#[test]
fn a_least_cost_counts_the_halves_chosen() {
    let three = [StaticAbility::MinimumTotalMana {
        spells: ObjectFilter::spell(),
        mana: 3,
    }];
    let least = |cost, pool| paid(&three, cost, pool);
    // {1}{W}{U}, {2}{U}, {2}{W} or {2}{2}.
    for pool in ["WUC", "UCC", "WCC", "CCCC"] {
        assert_eq!(least("{2/W}{2/U}", pool), Some(pool.len()), "{pool}");
    }
    assert_eq!(least("{2/W}{2/U}", "CCC"), None);
    assert_eq!(least("{2/W}{2/U}", "WU"), None);
    // {W}{U}{B} costs three, {W}{U}{2} less {2} would cost two.
    let less = |pool| {
        let both = [three[0].clone(), costs_less(2)];
        paid(&both, "{2/W}{2/U}{2/B}", pool)
    };
    for pool in ["WUB", "UCC", "WCC", "BCC", "CCCC"] {
        assert_eq!(less(pool), Some(pool.len()), "{pool}");
    }
    assert_eq!(less("CCC"), None);
}

/// Rules 601.2f, 702.119a: a reduction that a cost chosen for it makes comes
/// before the least it costs too.
#[test]
fn the_least_cost_comes_after_an_emerge_reduction() {
    let three = [StaticAbility::MinimumTotalMana {
        spells: ObjectFilter::spell(),
        mana: 3,
    }];
    let emerging = spell("{7}").with_ability(Ability::emerge("{4}{U}"));
    for (pool, cast) in [("UCC", true), ("UC", false)] {
        let s = position(&three, emerging.clone(), pool)
            .battlefield(P0, &[SERRA_ANGEL])
            .build();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(angel)],
            ..Payment::from_pool()
        };
        assert_eq!(cast_for(&s, 0, payment).is_ok(), cast, "{pool}");
    }
}

/// Rule 601.2f: a reduction reduces any amount of mana paid in addition, as
/// it does every additional cost.
#[test]
fn a_reduction_takes_from_mana_paid_for_counters() {
    let counters = StaticAbility::OptionalManaForCounters {
        spells: ObjectFilter::spell(),
        counter: CounterKind::PlusOnePlusOne,
    };
    let bear = CardDefinition::creature(OracleId::new("test-spell"), "Spell", "{G}", &[], 1, 1);
    let s = position(&[counters, costs_less(1)], bear, "GGG").build();
    let source = s.find_on_battlefield_named(P0, "Law").unwrap();
    let paying = |amount| Payment {
        additional: vec![AdditionalCost::ManaForCounters { source, amount }],
        ..Payment::from_pool()
    };
    assert!(cast_for(&s, 0, paying(4)).is_err());
    let s = resolve_top(&cast_for(&s, 0, paying(3)).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let bear = s.find_on_battlefield_named(P0, "Spell").unwrap();
    let bear = s.object(bear).unwrap();
    assert_eq!(bear.counter(&CounterKind::PlusOnePlusOne), 3);
}

/// Rules 107.4e-f, 118.13a: a {2/B} paid with life is one whose {B} was
/// chosen, so a reduction takes from the {2} of the others.
#[test]
fn a_half_paid_with_life_isnt_reduced() {
    let blood = StaticAbility::PayLifeForMana(Color::Black);
    let mana = |n, life, pool: &str| {
        let s = position(
            &[blood.clone(), costs_less(n)],
            spell("{2/B}{2/B}{2/B}"),
            pool,
        );
        let payment = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        let after = cast_for(&s.build(), 0, payment).ok()?;
        assert_eq!(after.player(P0).life, 20 - 2 * life as i32);
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    // {B}{2} less {2}; {2}{2} less {2}.
    assert_eq!(mana(2, 1, "B"), Some(1));
    assert_eq!(mana(2, 1, "C"), None);
    assert_eq!(mana(2, 1, "CC"), Some(2));
    assert_eq!(mana(2, 2, ""), Some(0));
    assert_eq!(mana(1, 2, ""), None);
    assert_eq!(mana(1, 2, "C"), Some(1));
}

/// What `payers` (with these colors) leave of a cost for `pool` to pay,
/// tapped for convoke.
fn convoked(cost: &str, payers: &[&str], pool: &str) -> Option<usize> {
    let mut s = position(
        &[],
        spell(cost).with_ability(Ability::Keyword(Keyword::Convoke)),
        pool,
    );
    for (i, colors) in payers.iter().enumerate() {
        let name = format!("Creature {i}");
        let id = OracleId::new(format!("test-creature-{i}"));
        let mut creature = CardDefinition::creature(id, &name, "{0}", &[], 1, 1);
        creature.colors = colors.chars().filter_map(Color::from_symbol).collect();
        s = s.permanent(P0, creature);
    }
    let s = s.build();
    let creatures = s.permanents().filter(|o| o.card.is_creature());
    let creatures = creatures.map(|o| o.id).collect();
    let after = cast_for(&s, 0, with(AdditionalCost::Convoke(creatures))).ok()?;
    Some(pool.len() - after.player(P0).mana_pool.total() as usize)
}

fn with(additional: AdditionalCost) -> Payment {
    Payment {
        additional: vec![additional],
        ..Payment::from_pool()
    }
}

/// Rule 702.51a: a creature tapped for convoke pays for the {G} of a {2/G} if
/// it's green, or for {1} of its {2}, whatever it is.
#[test]
fn convoke_pays_for_the_half_chosen() {
    let two = "{2/G}{2/U}";
    assert_eq!(convoked(two, &["G"], "U"), Some(1));
    assert_eq!(convoked(two, &["G"], "CC"), Some(2));
    assert_eq!(convoked(two, &["G"], "C"), None);
    assert_eq!(convoked(two, &["G", "G"], "C"), Some(1));
    assert_eq!(convoked(two, &["G", "U"], ""), Some(0));
    assert_eq!(convoked(two, &["G", "R", "R"], ""), Some(0));
    // Two red creatures pay for either {2}, which leaves the other symbol.
    for pool in ["G", "U"] {
        assert_eq!(convoked(two, &["R", "R"], pool), Some(1), "{pool}");
    }
    assert_eq!(convoked(two, &["R", "R"], "C"), None);
    assert_eq!(convoked(two, &["R", "R"], "CC"), Some(2));
    assert_eq!(convoked(two, &["R", "R", "R"], "C"), Some(1));
    assert_eq!(convoked(two, &["R", ""], "G"), Some(1));
    assert_eq!(convoked(two, &["R", "R", "R", "R"], ""), Some(0));
    assert_eq!(convoked(two, &["R", "R", "R", "R", "R"], ""), None);
    assert_eq!(convoked("{C/W}", &["W"], ""), Some(0));
    assert_eq!(convoked("{C/W}", &["R"], ""), None);
}

/// Rule 702.51a: a creature of two colors pays for a mana of either.
#[test]
fn a_creature_of_two_colors_pays_for_either() {
    for (pool, paid) in [("G", Some(1)), ("W", Some(1)), ("C", None)] {
        assert_eq!(convoked("{G}{W}", &["GW"], pool), paid, "{pool}");
        assert_eq!(convoked("{1}{G}{W}", &["GW", "R"], pool), paid, "{pool}");
    }
    assert_eq!(convoked("{G}{W}{U}", &["GW", "WU"], "G"), Some(1));
    assert_eq!(convoked("{G}{W}{U}", &["GW", "WU"], "W"), Some(1));
    assert_eq!(convoked("{G}{W}{U}", &["GW", "WU"], "U"), Some(1));
    assert_eq!(convoked("{G}{W}", &["GW", "G"], ""), Some(0));
    assert_eq!(convoked("{G}{W}", &["G", "G"], ""), None);
}

/// Rules 702.66a, 702.126a: a card exiled for delve and an artifact tapped
/// for improvise each pay for {1} of the {2} chosen, and never for more than
/// there is.
#[test]
fn delve_and_improvise_pay_for_the_two_chosen() {
    let delved = |n: usize, pool: &str| {
        let card = spell("{2/G}{2/U}{2/R}").with_ability(Ability::Keyword(Keyword::Delve));
        let s = position(&[], card, pool)
            .graveyard(P0, &vec![FOREST; n])
            .build();
        let cards = s.player(P0).graveyard.to_vec();
        let after = cast_for(&s, 0, with(AdditionalCost::Delve(cards))).ok()?;
        assert_eq!(after.player(P0).graveyard.len(), 0);
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    let improvised = |n: usize, pool: &str| {
        let card = spell("{2/G}{2/U}{2/R}").with_ability(Ability::improvise());
        let s = position(&[], card, pool)
            .battlefield(P0, &vec![ORNITHOPTER; n])
            .build();
        let artifacts = s.find_all_on_battlefield(P0, &ORNITHOPTER);
        let after = cast_for(&s, 0, with(AdditionalCost::Improvise(artifacts))).ok()?;
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    for paid in [&delved as &dyn Fn(_, &str) -> _, &improvised] {
        // One pays for {1} of the {2} chosen for {2/R}.
        assert_eq!(paid(1, "GUC"), Some(3));
        assert_eq!(paid(1, "GU"), None);
        assert_eq!(paid(2, "GU"), Some(2));
        assert_eq!(paid(2, "UR"), Some(2));
        // Three pay for two of them, so one {2} more is needed than {G}{U}.
        assert_eq!(paid(3, "GU"), Some(2));
        assert_eq!(paid(3, "G"), None);
        assert_eq!(paid(4, "G"), Some(1));
        assert_eq!(paid(5, "C"), Some(1));
        assert_eq!(paid(6, ""), Some(0));
        assert_eq!(paid(7, "GUR"), None);
    }
}

/// Rules 601.2f, 702.51b: a reduction comes first, and convoke pays for what
/// it leaves.
#[test]
fn convoke_comes_after_a_reduction() {
    let s = position(
        &[costs_less(1)],
        spell("{2/G}{2/U}").with_ability(Ability::Keyword(Keyword::Convoke)),
        "U",
    )
    .battlefield(P0, &[RAGING_REDCAP])
    .build();
    let redcap = s.find_on_battlefield(P0, &RAGING_REDCAP).unwrap();
    let after = cast_for(&s, 0, with(AdditionalCost::Convoke(vec![redcap]))).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
}

/// Rule 702.132a: the generic mana another player may pay for with assist is
/// that of each {2} there may be.
#[test]
fn assist_pays_for_the_two_chosen() {
    let s = position(&[], spell("{2/W}{2/W}").with_ability(Ability::assist()), "")
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[FOREST; 5])
        .build();
    let helped = Payment {
        additional: vec![AdditionalCost::Assist(P1)],
        ..Payment::default()
    };
    let asked = cast_for(&s, 0, helped).unwrap();
    assert!(matches!(
        asked.pending,
        Some(Decision::Assist { generic: 4, .. })
    ));
    let pays = |s: &GameState, player, lands: &[ObjectId]| {
        let payment = Payment {
            times: lands.len() as u32,
            ..Payment::tap(lands)
        };
        let action = GameAction::PayCost {
            player,
            payment: Some(payment),
        };
        apply(s, action, &ApplyFlags::NONE)
    };
    let theirs = s.find_all_on_battlefield(P1, &FOREST);
    assert!(pays(&asked, P1, &theirs).is_err());
    let rest = pays(&asked, P1, &theirs[..2]).unwrap();
    let Some(Decision::PayAssisted { mana, .. }) = &rest.pending else {
        panic!("{:?}", rest.pending);
    };
    assert_eq!(mana.to_string(), "{2/W}{2/W} less {2}");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cast = pays(&rest, P0, &plains).unwrap();
    assert_eq!(cast.stack.len(), 1);
}

/// Rules 602.2b, 601.2b, 601.2f: so it is with an activation cost, and one
/// that can't be reduced to less than one mana.
#[test]
fn a_reduction_of_an_activation_cost_takes_from_the_two_chosen() {
    let ability = |cost: &str| {
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![],
            Effect::gain_life(1),
        )
    };
    let reduced = |amount, min_mana, cost: &str, pool: &str| {
        let mut less = StaticAbility::activation_cost_reduction(
            ObjectFilter::creature(),
            Amount::Fixed(amount),
        );
        if let StaticAbility::ActivationCostReduction { min_mana: min, .. } = &mut less {
            *min = min_mana;
        }
        let sage = CardDefinition::creature(OracleId::new("test-sage"), "Sage", "{0}", &[], 1, 1)
            .with_ability(ability(cost));
        let s = position(&[less], spell("{0}"), pool)
            .permanent(P0, sage)
            .build();
        let sage = s.find_on_battlefield_named(P0, "Sage").unwrap();
        let after = activate(&s, P0, sage, 0, vec![], Payment::from_pool()).ok()?;
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    assert_eq!(reduced(2, 0, "{2/U}{2/B}", "U"), Some(1));
    assert_eq!(reduced(2, 0, "{2/U}{2/B}", "B"), Some(1));
    assert_eq!(reduced(2, 0, "{2/U}{2/B}", "R"), None);
    assert_eq!(reduced(2, 0, "{2/U}{2/B}", "RR"), Some(2));
    assert_eq!(reduced(2, 0, "{2/U}", ""), Some(0));
    assert_eq!(reduced(2, 1, "{2/U}", ""), None);
    assert_eq!(reduced(2, 1, "{2/U}", "R"), Some(1));
    assert_eq!(reduced(4, 1, "{2/U}{2/B}", "R"), Some(1));
}

/// Rules 118.13b, 601.2f: and with a cost paid as a spell resolves: "unless
/// you pay its mana cost reduced by up to {2}".
#[test]
fn a_reduced_cost_paid_as_a_spell_resolves() {
    let pays = CardDefinition::instant(OracleId::new("test-spell"), "Spell", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::ManaCostOf {
                of: Objects::Target(0),
                reduced_by: 2,
            },
            then: Some(Box::new(Effect::gain_life(1))),
            otherwise: None,
        },
    );
    let beast = CardDefinition::creature(
        OracleId::new("test-beast"),
        "Beast",
        "{2/G}{2/U}",
        &[],
        3,
        3,
    );
    let s = position(&[], pays, "U").permanent(P0, beast).build();
    let beast = s.find_on_battlefield_named(P0, "Beast").unwrap();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(beast)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let asked = queries::pending_description(&s).unwrap().text;
    assert!(asked.contains("{2/G}{2/U} less {2}"), "{asked}");
    let paid = GameAction::PayCost {
        player: P0,
        payment: Some(Payment::from_pool()),
    };
    let s = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// The queries find such a payment: lands, creatures and cards that pay
/// together, and how many mana it takes.
#[test]
fn queries_pay_for_the_half_chosen() {
    let three = "{2/G}{2/U}{2/R}";
    let s = position(&[costs_less(1)], spell(three), "")
        .battlefield(P0, &[MOUNTAIN; 4])
        .build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let cast = queries::cast_action(&s, card, false, None).expect("{2}{2}{R} less {1}");
    let after = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    let untapped = |s: &GameState| s.permanents().filter(|o| !o.tapped).count();
    assert_eq!(untapped(&after), 1, "the enchantment");
    let s = position(&[costs_less(1)], spell(three), "")
        .battlefield(P0, &[MOUNTAIN; 3])
        .build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    assert!(queries::cast_action(&s, card, false, None).is_none());

    let convoke = spell("{2/G}{2/U}").with_ability(Ability::Keyword(Keyword::Convoke));
    let s = position(&[], convoke, "")
        .battlefield(P0, &[ISLAND, RAGING_REDCAP, RAGING_REDCAP])
        .build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let cast = queries::cast_action(&s, card, false, None).expect("two creatures and {U}");
    let after = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert_eq!(untapped(&after), 1);
}

/// Rules 107.3b, 118.7b: an X chosen is generic mana, which a reduction
/// written in mana symbols takes from too.
#[test]
fn a_reduction_in_symbols_takes_from_the_x_chosen() {
    let cast = |less: &str, only, cost: &str, pool: &str, x| {
        let s = position(&[costs_less_mana(less, only)], spell(cost), pool).build();
        let after = cast_for(&s, x, Payment::from_pool()).ok()?;
        Some(pool.len() - after.player(P0).mana_pool.total() as usize)
    };
    for less in ["{2}", "{W}{U}", "{2/W}"] {
        assert_eq!(cast(less, false, "{X}{R}", "RC", 3), Some(2), "{less}");
        assert_eq!(cast(less, false, "{X}{R}", "R", 3), None, "{less}");
        assert_eq!(cast(less, false, "{X}{R}", "R", 1), Some(1), "{less}");
        assert_eq!(cast(less, false, "{X}{1}{R}", "R", 1), Some(1), "{less}");
    }
    assert_eq!(cast("{W}{U}", true, "{X}{R}", "RC", 3), None);
}

/// Such a cost says what changes it, and is saved with it; any other is
/// saved as it was before one could.
#[test]
fn a_cost_says_what_changes_it() {
    use mtg_engine::mana::CostChange;
    let two = ManaCost::parse("{2/G}{2/U}").unwrap();
    let green = CostChange::Less {
        types: vec![ManaType::Green],
        generic: 1,
    };
    for (then, words) in [
        (vec![], "{2/G}{2/U}"),
        (vec![CostChange::LessGeneric(2)], "{2/G}{2/U} less {2}"),
        (
            vec![CostChange::LessGeneric(1), green, CostChange::AtLeast(3)],
            "{2/G}{2/U} less {1}{G}, at least {3}",
        ),
        (
            vec![CostChange::PaidFor(vec![Color::Red]); 2],
            "{2/G}{2/U} less {2}",
        ),
    ] {
        let cost = ManaCost {
            then,
            ..two.clone()
        };
        assert_eq!(cost.to_string(), words);
        let saved = serde_json::to_value(&cost).unwrap();
        assert_eq!(serde_json::from_value::<ManaCost>(saved).unwrap(), cost);
    }
    let saved =
        serde_json::json!({ "symbols": [{ "MonoHybrid": "Green" }, { "MonoHybrid": "Blue" }] });
    assert_eq!(serde_json::to_value(&two).unwrap(), saved);
}
