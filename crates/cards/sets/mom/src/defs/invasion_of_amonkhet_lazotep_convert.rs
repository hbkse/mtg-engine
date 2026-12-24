use crate::helpers::*;
use crate::ids::INVASION_OF_AMONKHET_LAZOTEP_CONVERT;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Amonkhet: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, each player mills three cards, then each opponent discards a card and you draw a card. (To mill three cards, a player puts the top three cards of their library into their graveyard.)
// // Lazotep Convert: You may have this creature enter as a copy of any creature card in a graveyard, except it's a 4/4 black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_AMONKHET_LAZOTEP_CONVERT,
        "Invasion of Amonkhet",
        "{1}{U}{B}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(3),
            },
            discard_for(1, PlayerRef::EachOpponent),
            Effect::draw(1),
        ]))
        .with_text("When this Siege enters, each player mills three cards, then each opponent discards a card and you draw a card."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_AMONKHET_LAZOTEP_CONVERT,
            "Lazotep Convert",
            "",
            &["Zombie"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Blue, Color::Black])
        // Rule 707.9b: a 4/4 black Zombie in addition to its other colors and
        // types.
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            except: CopyExceptions {
                power_toughness: Some((4, 4)),
                add_colors: vec![Color::Black],
                add_subtypes: vec!["Zombie".into()],
                ..Default::default()
            },
            then: None,
        })),
    )
}
