use crate::helpers::*;
use crate::ids::ULASHT_THE_HATE_SEED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ulasht, the Hate Seed: Ulasht enters with a +1/+1 counter on it for each other red creature you control and a +1/+1 counter on it for each other green creature you control.
// {1}, Remove a +1/+1 counter from Ulasht: Choose one —
// • Ulasht deals 1 damage to target creature.
// • Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    // One enters-with-counters of the sum (rule 614.1c): a red-green creature
    // counts once for each color.
    let others = |color: Color| count(creatures_you_control().color(color).other());
    let counters = Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Minus(
            Box::new(others(Color::Red)),
            Box::new(Amount::Scaled(Box::new(others(Color::Green)), -1)),
        ),
        condition: None,
    });
    CardDefinition::creature(
        ULASHT_THE_HATE_SEED,
        "Ulasht, the Hate Seed",
        "{2}{R}{G}",
        &["Hellion", "Hydra"],
        0,
        0,
    )
    .legendary()
    .with_ability(counters)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                mtg_engine_core::ability::SpellMode::new(
                    vec![TargetSpec::creature()],
                    Effect::damage(1, 0),
                ),
                mtg_engine_core::ability::SpellMode::new(
                    vec![],
                    Effect::create_tokens(token("gpt", token_ids::SAPROLING), 1),
                ),
            ],
            ..ActivatedAbility::new(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}, Remove a +1/+1 counter from Ulasht: Choose one —"),
    )
}
