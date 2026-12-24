use crate::helpers::*;
use crate::ids::CHITTERSPITTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Chitterspitter: At the beginning of your upkeep, you may sacrifice a token. If you do, put an acorn counter on this artifact.
// Squirrels you control get +1/+1 for each acorn counter on this artifact.
// {G}, {T}: Create a 1/1 green Squirrel creature token.
pub fn card() -> CardDefinition {
    let acorns = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("acorn")),
    };
    CardDefinition::artifact(CHITTERSPITTER, "Chitterspitter", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().you_control().token(true),
                    },
                    then: Some(Box::new(put_counters(Objects::This, named("acorn"), 1))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, you may sacrifice a token. If you do, put an acorn counter on this artifact."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Squirrel").you_control(),
            power: acorns(),
            toughness: acorns(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 1),
            )
            .with_text("{G}, {T}: Create a 1/1 green Squirrel creature token."),
        )
}
