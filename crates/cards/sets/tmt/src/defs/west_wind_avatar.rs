use crate::helpers::*;
use crate::ids::WEST_WIND_AVATAR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// West Wind Avatar: Trample
// Whenever this creature enters or attacks, you may sacrifice a token or a land. If you do, you gain 3 life.
// Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        WEST_WIND_AVATAR,
        "West Wind Avatar",
        "{5}{G}{G}",
        &["Cat", "Spirit", "Avatar"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().any_of(vec![
                        any().token(true),
                        any().with_type(CardType::Land),
                    ]),
                },
                then: Some(Box::new(Effect::gain_life(3))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature enters or attacks, you may sacrifice a token or a land. If you do, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered_if(Trigger::your_end_step(), disappear(), vec![], Effect::draw(1))
            .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, draw a card."),
    )
}
