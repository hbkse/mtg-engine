//! Behaviour tests for the nonbasic lands of Dominaria United (DMU): each
//! test plays or activates the land and checks the result against its
//! oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Taps `source` for its mana ability `ability` that adds colors chosen
/// among a set (106.1a), naming the one wanted.
fn combo(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    mana: ManaType,
) -> Result<GameState, InvalidAction> {
    activate(
        s,
        P0,
        source,
        ability,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source,
                ability,
                mana: vec![mana],
            }],
            ..Payment::default()
        },
    )
}

fn mana_of(basic: &str) -> ManaType {
    match basic {
        "Plains" => ManaType::White,
        "Island" => ManaType::Blue,
        "Swamp" => ManaType::Black,
        "Mountain" => ManaType::Red,
        "Forest" => ManaType::Green,
        other => panic!("not a basic land type: {other}"),
    }
}

/// The ten dual lands: "({T}: Add {A} or {B}.) This land enters tapped."
/// Each has both basic land types and taps for either color.
#[test]
fn the_tapped_dual_lands_enter_tapped_and_tap_for_either_color() {
    let duals: [(OracleId, [&str; 2]); 10] = [
        (CONTAMINATED_AQUIFER, ["Island", "Swamp"]),
        (GEOTHERMAL_BOG, ["Swamp", "Mountain"]),
        (HAUNTED_MIRE, ["Swamp", "Forest"]),
        (IDYLLIC_BEACHFRONT, ["Plains", "Island"]),
        (MOLTEN_TRIBUTARY, ["Island", "Mountain"]),
        (RADIANT_GROVE, ["Forest", "Plains"]),
        (SACRED_PEAKS, ["Mountain", "Plains"]),
        (SUNLIT_MARSH, ["Plains", "Swamp"]),
        (TANGLED_ISLET, ["Forest", "Island"]),
        (WOODED_RIDGELINE, ["Mountain", "Forest"]),
    ];
    for (land, types) in duals {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert!(s.object(id).unwrap().tapped, "{land} enters tapped");
        let chars = s.characteristics(id).unwrap();
        for t in types {
            assert!(chars.has_subtype(t), "{land} is a {t}");
        }

        // Untapped, it taps for either color (and no other).
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = bf(&s, P0, &land);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .expect("a mana ability");
        for t in types {
            let tapped = activate_for_mana(&s, P0, id, i, Payment::default(), mana_of(t)).unwrap();
            assert_eq!(tapped.player(P0).mana_pool.get(mana_of(t)), 1);
        }
        let other = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .into_iter()
            .find(|t| !types.contains(t))
            .unwrap();
        assert!(activate_for_mana(&s, P0, id, i, Payment::default(), mana_of(other)).is_err());
    }
}

/// Plaza of Heroes: "{T}: Add {C}. {T}: Add one mana of any color. Spend
/// this mana only to cast a legendary spell. {T}: Add one mana of any color
/// among legendary permanents you control. {3}, {T}, Exile this land: Target
/// legendary creature gains hexproof and indestructible until end of turn."
#[test]
fn plaza_of_heroes_mana_abilities() {
    let s = Scenario::new().battlefield(P0, &[PLAZA_OF_HEROES]).build();
    let plaza = bf(&s, P0, &PLAZA_OF_HEROES);
    let mana_abilities: Vec<usize> = s
        .abilities_of(plaza)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.text.is_none()))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(mana_abilities.len(), 3);

    // {C}.
    let c = activate(&s, P0, plaza, mana_abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);

    // Any color, for legendary spells only: Talrand ({2}{U}{U}) can use it,
    // Grizzly Bears can't.
    let with_pool = |extra: &[(ManaType, u32)], card: OracleId| {
        let mut b = Scenario::new()
            .battlefield(P0, &[PLAZA_OF_HEROES])
            .hand(P0, std::slice::from_ref(&card));
        for (t, n) in extra {
            b = b.mana(P0, *t, *n);
        }
        let s = b.build();
        let plaza = bf(&s, P0, &PLAZA_OF_HEROES);
        let any = activate_for_mana(
            &s,
            P0,
            plaza,
            mana_abilities[1],
            Payment::default(),
            ManaType::Green,
        )
        .unwrap();
        try_cast(&any, P0, &card, vec![], Payment::from_pool())
    };
    // Green from the Plaza + {1} pays Grizzly Bears' {1}{G} only if not
    // restricted: it is restricted, so it's refused.
    assert!(with_pool(&[(ManaType::Colorless, 1)], GRIZZLY_BEARS).is_err());
    // The same Plaza mana pays for a legendary spell: Talrand costs
    // {2}{U}{U}; the restricted mana pays one of the generic.
    assert!(
        with_pool(
            &[(ManaType::Blue, 2), (ManaType::Colorless, 1)],
            TALRAND_SKY_SUMMONER
        )
        .is_ok()
    );

    // Any color among legendary permanents you control.
    let s = Scenario::new()
        .battlefield(P0, &[PLAZA_OF_HEROES, TALRAND_SKY_SUMMONER])
        .build();
    let plaza = bf(&s, P0, &PLAZA_OF_HEROES);
    let blue = combo(&s, plaza, mana_abilities[2], ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(
        combo(&s, plaza, mana_abilities[2], ManaType::Red).is_err(),
        "no legendary permanent is red"
    );
    // With no legendary permanent there is no color to add.
    let s = Scenario::new()
        .battlefield(P0, &[PLAZA_OF_HEROES, GRIZZLY_BEARS])
        .build();
    let plaza = bf(&s, P0, &PLAZA_OF_HEROES);
    assert!(
        combo(&s, plaza, mana_abilities[2], ManaType::Green).is_err(),
        "nothing legendary: no color to add"
    );
}

#[test]
fn plaza_of_heroes_protects_a_legendary_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAZA_OF_HEROES, TALRAND_SKY_SUMMONER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let plaza = bf(&s, P0, &PLAZA_OF_HEROES);
    let talrand = bf(&s, P0, &TALRAND_SKY_SUMMONER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, plaza, "Exile this land");
    assert!(
        activate(
            &s,
            P0,
            plaza,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the target must be legendary"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            plaza,
            i,
            vec![Target::Object(talrand)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &PLAZA_OF_HEROES).is_none());
    assert!(s.has_keyword(talrand, Keyword::Hexproof));
    assert!(s.has_keyword(talrand, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
}
