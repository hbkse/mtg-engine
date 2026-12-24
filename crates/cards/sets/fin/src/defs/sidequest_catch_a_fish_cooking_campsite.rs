use crate::helpers::*;
use crate::ids::SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sidequest: Catch a Fish: At the beginning of your upkeep, look at the top card of your library. If it's an artifact or creature card, you may reveal it and put it into your hand. If you put a card into your hand this way, create a Food token and transform this enchantment.
// // Cooking Campsite: {T}: Add {W}.
// {3}, {T}, Sacrifice an artifact: Put a +1/+1 counter on each creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE,
        "Sidequest: Catch a Fish",
        "{2}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::create_tokens(token("fin", token_ids::FOOD), 1),
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, look at the top card of your library. If it's an artifact or creature card, you may reveal it and put it into your hand. If you put a card into your hand this way, create a Food token and transform this enchantment."),
    )
    .with_back_face(
        CardDefinition::land(
            SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE,
            "Cooking Campsite",
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![],
                put_counters(
                    Objects::Matching(creatures_you_control()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            )
            .with_text("{3}, {T}, Sacrifice an artifact: Put a +1/+1 counter on each creature you control. Activate only as a sorcery."),
        ),
    )
}
