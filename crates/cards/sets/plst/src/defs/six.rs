use crate::helpers::*;
use crate::ids::SIX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Six: Reach
// Whenever Six attacks, mill three cards. You may put a land card from among them into your hand.
// During your turn, nonland permanent cards in your graveyard have retrace. (You may cast permanent cards from your graveyard by discarding a land card in addition to paying their other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIX, "Six", "{2}{G}", &["Treefolk"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("Whenever Six attacks, mill three cards. You may put a land card from among them into your hand."),
        )
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::YourTurn,
            ability: Box::new(StaticAbility::GrantAbility {
                filter: nonland_permanent_card_in_your_graveyard().not_type(CardType::Land),
                ability: Box::new(Ability::retrace()),
            }),
        }))
}
