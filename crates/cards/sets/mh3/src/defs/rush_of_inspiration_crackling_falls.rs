use crate::ids::RUSH_OF_INSPIRATION_CRACKLING_FALLS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;

// Rush of Inspiration: Draw two cards. Then discard a card at random unless you pay {E}{E} (two energy counters).
// // Crackling Falls: This land enters tapped.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        RUSH_OF_INSPIRATION_CRACKLING_FALLS,
        "Rush of Inspiration",
        "{1}{U/R}{U/R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(2),
                },
                then: None,
                otherwise: Some(Box::new(Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                })),
            },
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(RUSH_OF_INSPIRATION_CRACKLING_FALLS, "Crackling Falls")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::Blue,
                ManaType::Red,
            ])),
    )
}
