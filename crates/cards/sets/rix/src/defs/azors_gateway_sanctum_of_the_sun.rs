use crate::helpers::*;
use crate::ids::AZORS_GATEWAY_SANCTUM_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, ManaProduce, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Azor's Gateway: {1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform it.
// // Sanctum of the Sun: (Transforms from Azor's Gateway.)
// {T}: Add X mana of any one color, where X is your life total.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        AZORS_GATEWAY_SANCTUM_OF_THE_SUN,
        "Azor's Gateway",
        "{2}",
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::ExiledWithThis,
                            what: Aggregate::DistinctManaValues,
                        },
                        n: 5,
                    },
                    Effect::seq(vec![
                        Effect::gain_life(5),
                        Effect::Untap(Objects::This),
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("{1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform it."),
    )
    .with_back_face(
        CardDefinition::land(AZORS_GATEWAY_SANCTUM_OF_THE_SUN, "Sanctum of the Sun")
            .legendary()
            .with_ability(mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: all_colors(),
                    count: Amount::LifeOf(PlayerRef::Controller),
                }),
            )),
    )
}
