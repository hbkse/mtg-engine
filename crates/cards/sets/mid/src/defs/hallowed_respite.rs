use crate::helpers::*;
use crate::ids::HALLOWED_RESPITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hallowed Respite: Exile target nonlegendary creature, then return it to the battlefield under its owner's control. If it entered under your control, put a +1/+1 counter on it. Otherwise, tap it.
// Flashback {1}{W}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HALLOWED_RESPITE, "Hallowed Respite", "{W}{U}")
        .with_ability(Ability::flashback("{1}{W}{U}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_supertype(Supertype::Legendary),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("entered"),
                        filter: ObjectFilter::permanent().you_control(),
                    },
                    plus_one_counter_on(Objects::named("entered")),
                    Effect::Tap(Objects::named("entered")),
                ),
            ]),
        )
}
