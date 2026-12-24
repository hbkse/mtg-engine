use crate::ids::GERRARD_WEATHERLIGHT_HERO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gerrard, Weatherlight Hero: First strike
// When Gerrard dies, exile it and return to the battlefield all artifact and creature cards in your graveyard that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERRARD_WEATHERLIGHT_HERO,
        "Gerrard, Weatherlight Hero",
        "{2}{R}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .you_own()
                            .put_into_graveyard_from_battlefield_this_turn(),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("When Gerrard dies, exile it and return to the battlefield all artifact and creature cards in your graveyard that were put there from the battlefield this turn."),
    )
}
