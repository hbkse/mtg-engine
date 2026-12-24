use crate::helpers::*;
use crate::ids::TOXRILL_THE_CORROSIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Toxrill, the Corrosive: At the beginning of each end step, put a slime counter on each creature you don't control.
// Creatures you don't control get -1/-1 for each slime counter on them.
// Whenever a creature you don't control with a slime counter on it dies, create a 1/1 black Slug creature token.
// {U}{B}, Sacrifice a Slug: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOXRILL_THE_CORROSIVE,
        "Toxrill, the Corrosive",
        "{5}{B}{B}",
        &["Slug", "Horror"],
        7,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            put_counters(Objects::Matching(opponents_creature()), named("slime"), 1),
        )
        .with_text("At the beginning of each end step, put a slime counter on each creature you don't control."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: opponents_creature(),
        power: Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Counters(named("slime")),
            }),
            -1,
        ),
        toughness: Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Counters(named("slime")),
            }),
            -1,
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature().with_counter(named("slime"))),
            vec![],
            Effect::create_tokens(token("vow", token_ids::SLUG), 1),
        )
        .with_text("Whenever a creature you don't control with a slime counter on it dies, create a 1/1 black Slug creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Slug").you_control()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{U}{B}, Sacrifice a Slug: Draw a card."),
    )
}
