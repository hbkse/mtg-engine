use crate::helpers::*;
use crate::ids::DEATH_IS_IRRELEVANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Death Is Irrelevant: Artifact creatures you control have indestructible.
// At the beginning of your end step, assimilate target creature card from a graveyard. (Put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATH_IS_IRRELEVANT, "Death Is Irrelevant", "{6}{B}{B}")
        .with_ability(Ability::grant(
            creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            Keyword::Indestructible,
        ))
        .with_ability(
            // Rule 701.72b.
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::assimilate_card(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, assimilate target creature card from a graveyard."),
        )
}
