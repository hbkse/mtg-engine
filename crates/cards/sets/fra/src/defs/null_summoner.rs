use crate::helpers::*;
use crate::ids::NULL_SUMMONER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Null Summoner: When this creature enters, if you cast it, target opponent reveals their hand. You choose a nonland card from it. Exile that card. Threshold — As long as there are seven or more cards in your graveyard, you may cast the exiled card, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NULL_SUMMONER, "Null Summoner", "{2}{U}{B}", &["Human", "Warlock"], 4, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::YouCastIt,
                vec![TargetSpec::opponent()],
                // Rule 607.2a: exiled "with" it, for the threshold
                // ability that refers to "the exiled card".
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("When this creature enters, if you cast it, target opponent reveals their hand. You choose a nonland card from it. Exile that card."),
        )
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(threshold()),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(Ability::as_long_as(
            threshold(),
            StaticAbility::AnyManaForSpells {
                spells: ObjectFilter::card_in_exile().exiled_with_source(),
            },
        ))
}
