use crate::helpers::*;
use crate::ids::TCHAKA_VENERABLE_KING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// T'Chaka, Venerable King: When T'Chaka enters, mill three cards, then you may put an artifact or land card from among the milled cards into your hand.
// {3}, Exile this card from your graveyard: You become the monarch. Activate only if you control your commander.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TCHAKA_VENERABLE_KING, "T'Chaka, Venerable King", "{G}{W}", &["Human", "Noble", "Hero"], 2, 2)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                // Rules 701.17a, 701.17c: the cards just milled, wherever they went.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[CardType::Artifact, CardType::Land]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When T'Chaka enters, mill three cards, then you may put an artifact or land card from among the milled cards into your hand."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                from_graveyard: true,
                condition: Some(you_control_one(ObjectFilter::permanent().commander().owned_by(ControllerFilter::You))),
                ..ActivatedAbility::new(
                    vec![mana("{3}"), Cost::ExileThis],
                    vec![],
                    Effect::become_monarch(PlayerRef::Controller),
                )
            })
            .with_text("{3}, Exile this card from your graveyard: You become the monarch. Activate only if you control your commander."),
        )
}
