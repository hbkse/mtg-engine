use crate::helpers::mana;
use crate::ids::PENDANT_OF_PROSPERITY;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Pendant of Prosperity: This artifact enters under the control of an opponent of your choice.
// {2}, {T}: Draw a card, then you may put a land card from your hand onto the battlefield. This artifact's owner draws a card, then that player may put a land card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    let draw_and_put_a_land = |player: PlayerRef| {
        [
            Effect::DrawCards {
                player,
                count: Amount::Fixed(1),
            },
            Effect::ChooseCards {
                chooser: player,
                from: CardSource::HandOf(player),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]
    };
    CardDefinition::artifact(PENDANT_OF_PROSPERITY, "Pendant of Prosperity", "{3}")
        // Rules 614.1c / 614.12 / 110.2: chosen as it enters, and it enters
        // under that opponent's control.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(
            StaticAbility::EntersUnderChosenPlayersControl,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(
                    [PlayerRef::Controller, PlayerRef::OwnerOfThis]
                        .into_iter()
                        .flat_map(draw_and_put_a_land)
                        .collect(),
                ),
            )
            .with_text("{2}, {T}: Draw a card, then you may put a land card from your hand onto the battlefield. This artifact's owner draws a card, then that player may put a land card from their hand onto the battlefield."),
        )
}
