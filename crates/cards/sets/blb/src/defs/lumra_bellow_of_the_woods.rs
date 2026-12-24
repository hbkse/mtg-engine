use crate::helpers::*;
use crate::ids::LUMRA_BELLOW_OF_THE_WOODS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lumra, Bellow of the Woods: Reach, vigilance
// Lumra's power and toughness are each equal to the number of lands you control.
// When Lumra enters, mill four cards. Then return all land cards from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        LUMRA_BELLOW_OF_THE_WOODS,
        "Lumra, Bellow of the Woods",
        "{4}{G}{G}",
        &["Elemental", "Bear"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .you_own(),
                    ),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("When Lumra enters, mill four cards. Then return all land cards from your graveyard to the battlefield tapped."),
    )
}
