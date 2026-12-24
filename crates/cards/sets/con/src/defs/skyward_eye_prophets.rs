use crate::ids::SKYWARD_EYE_PROPHETS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skyward Eye Prophets: Vigilance
// {T}: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(SKYWARD_EYE_PROPHETS, "Skyward Eye Prophets", "{3}{G}{W}{U}", &["Human", "Wizard"], 3, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::if_else(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        },
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                        Effect::ReturnToHand(top()),
                    ),
                ]),
            )
            .with_text("{T}: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand."),
        )
}
