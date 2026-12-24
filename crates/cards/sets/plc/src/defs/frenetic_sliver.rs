use crate::helpers::*;
use crate::ids::FRENETIC_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Frenetic Sliver: All Slivers have "{0}: If this permanent is on the battlefield, flip a coin. If you win the flip, exile this permanent and return it to the battlefield under its owner's control at the beginning of the next end step. If you lose the flip, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENETIC_SLIVER,
        "Frenetic Sliver",
        "{1}{U}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                Effect::when(
                    Condition::this_on_battlefield(),
                    Effect::flip_coin(
                        Some(Effect::seq(vec![
                            Effect::exile(Objects::This).named("exiled"),
                            at_next_end_step(Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            }),
                        ])),
                        Some(Effect::sacrifice(Objects::This)),
                    ),
                ),
            )
            .with_text("{0}: If this permanent is on the battlefield, flip a coin. If you win the flip, exile this permanent and return it to the battlefield under its owner's control at the beginning of the next end step. If you lose the flip, sacrifice it."),
        ),
    }))
}
