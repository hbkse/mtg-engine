use crate::ids::MEETING_OF_THE_FIVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Meeting of the Five: Exile the top ten cards of your library. You may cast spells with exactly three colors from among them this turn. Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Spend this mana only to cast spells with exactly three colors.
pub fn card() -> CardDefinition {
    // Rule 105.2: a spell with exactly three colors.
    let three_colors = || {
        ObjectFilter::spell().with(Predicate::ColorCount {
            min: Some(3),
            max: Some(3),
        })
    };
    CardDefinition::sorcery(
        MEETING_OF_THE_FIVE,
        "Meeting of the Five",
        "{3}{W}{U}{B}{R}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: mtg_engine_core::effect::PlayerRef::Controller,
                count: Box::new(mtg_engine_core::effect::Amount::Fixed(10)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    spells: Some(three_colors()),
                    ..Default::default()
                },
            },
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![
                    White, White, Blue, Blue, Black, Black, Red, Red, Green, Green,
                ]),
                restriction: Some(ManaRestriction {
                    spells: Some(three_colors()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ]),
    )
}
