use crate::ids::PERPLEXING_CHIMERA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Perplexing Chimera: Whenever an opponent casts a spell, you may exchange control of this creature and that spell. If you do, you may choose new targets for the spell. (If the spell becomes a permanent, you control that permanent.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERPLEXING_CHIMERA,
        "Perplexing Chimera",
        "{4}{U}",
        &["Chimera"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            // Rules 603.5 / 608.2d: decided as it resolves. Rule 701.12a:
            // if either has gone, nothing is exchanged (and there are no
            // targets to choose, 115.7d).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ExchangeControl {
                        a: Objects::This,
                        b: Objects::Triggering,
                    }.named("exchanged"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exchanged"),
                            n: 1,
                        },
                        Effect::ChangeAnyTargetsOfTarget { target: Objects::Triggering },
                    ),
                ])),
            },
        )
        .with_text("Whenever an opponent casts a spell, you may exchange control of this creature and that spell. If you do, you may choose new targets for the spell."),
    )
}
