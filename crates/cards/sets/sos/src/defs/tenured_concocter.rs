use crate::helpers::*;
use crate::ids::TENURED_CONCOCTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tenured Concocter: Vigilance
// Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw a card.
// Infusion — This creature gets +2/+0 as long as you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TENURED_CONCOCTER, "Tenured Concocter", "{4}{G}", &["Troll", "Druid"], 4, 5)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw a card."),
        )
        .with_ability(Ability::as_long_as(
            gained_life_this_turn(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
}
