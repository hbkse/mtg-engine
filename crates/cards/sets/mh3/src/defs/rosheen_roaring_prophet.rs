use crate::helpers::{count, mana_ability};
use crate::ids::ROSHEEN_ROARING_PROPHET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, ManaProduce, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rosheen, Roaring Prophet: When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among them into your hand.
// {T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each card revealed this way. Spend this mana only on costs that contain {X}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROSHEEN_ROARING_PROPHET, "Rosheen, Roaring Prophet", "{2}{R}{G}", &["Giant", "Shaman"], 4, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(6),
                }
                .named("milled"),
                // Rule 701.17c: the milled cards, wherever they went.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).x_in_mana_cost(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among them into your hand."),
        )
        // Rule 605.3b: a mana ability; the cards are named with its
        // activation (`AdditionalCost::ManaAbilityChoice`).
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_control().x_in_mana_cost(),
                )
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::ProduceMana {
                    mana: ManaProduce::ChoiceCounted {
                        options: vec![ManaType::Colorless],
                        count: Amount::Scaled(
                            Box::new(count(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .among(Objects::named("revealed")),
                            )),
                            2,
                        ),
                    },
                    // Rules 106.6 / 107.3.
                    restriction: Some(ManaRestriction::only_costs_with_x()),
                    rider: None,
                    persistent: false,
                },
            ]),
        ))
}
