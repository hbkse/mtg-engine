use crate::helpers::*;
use crate::ids::MASKED_VANDAL;
use mtg_engine_core::ability::{Ability, Keyword::Changeling, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Masked Vandal: Changeling (This card is every creature type.)
// When this creature enters, you may exile a creature card from your graveyard. If you do, exile target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASKED_VANDAL, "Masked Vandal", "{1}{G}", &["Shapeshifter"], 1, 3)
        .with_keywords(&[Changeling])
        .with_ability(
            // "If you do": the target is chosen as the trigger goes on the stack.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 1,
                        },
                        Effect::exile(Objects::Target(0)),
                    ),
                ]),
            )
            .with_text("When this creature enters, you may exile a creature card from your graveyard. If you do, exile target artifact or enchantment an opponent controls."),
        )
}
