use crate::ids::INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Invasion of Alara: When this Siege enters, exile cards from the top of your library until you exile two nonland cards with mana value 4 or less. You may cast one of those two cards without paying its mana cost. Put one of them into your hand. Then put the other cards exiled this way on the bottom of your library in a random order.
// // Awaken the Maelstrom: Awaken the Maelstrom is all colors.
// Target player draws two cards. You may put an artifact card from your hand onto the battlefield. Create a token that's a copy of a permanent you control. Distribute three +1/+1 counters among one, two, or three creatures you control. Destroy target permanent an opponent controls.
pub fn card() -> CardDefinition {
    // "Nonland cards with mana value 4 or less", judged in exile.
    let small_nonland = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .not_type(CardType::Land)
            .max_mana_value(4)
    };
    let exiled_this_way = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    let the_two = || exiled_this_way().not_type(CardType::Land).max_mana_value(4);
    CardDefinition::battle(
        INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM,
        "Invasion of Alara",
        "{W}{U}{B}{R}{G}",
        &["Siege"],
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                // Rule 701.13a: until the second match (or the library runs
                // out).
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::MatchingCount {
                        filter: small_nonland(),
                        count: Amount::Fixed(2),
                    },
                    with_source: false,
                }.named("exiled"),
                // Rule 608.2g: cast while this resolves.
                Effect::CastAnyNumber {
                    what: Objects::Matching(the_two()),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
                // One of them (the other, if one was cast) to your hand;
                // one neither cast nor put into your hand stays in exile.
                Effect::choose_objects(PlayerRef::Controller, the_two(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled_this_way().except(small_nonland())),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("When this Siege enters, exile cards from the top of your library until you exile two nonland cards with mana value 4 or less. You may cast one of those two cards without paying its mana cost. Put one of them into your hand. Then put the other cards exiled this way on the bottom of your library in a random order."),
    )
    .with_back_face(
        CardDefinition::sorcery(INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM, "Awaken the Maelstrom", "")
            // "Awaken the Maelstrom is all colors": its color indicator.
            .with_color_indicator(&Color::ALL)
            .spell(
                vec![
                    TargetSpec::player(),
                    TargetSpec::object(ObjectFilter::permanent().opponent_controls()),
                ],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().you_control(),
                        1,
                    ).named("chosen"),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("chosen"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions::default(),
                        tapped: false,
},
                    // Rule 608.2d: divided as it resolves, each chosen
                    // creature getting at least one.
                    Effect::DistributeCounters {
                        among: ObjectFilter::creature().you_control(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(3),
                    },
                    Effect::Destroy(Objects::Target(1)),
                ]),
            ),
    )
}
