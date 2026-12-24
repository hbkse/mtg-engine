use crate::helpers::*;
use crate::ids::TRANSMOGRIFYING_WAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transmogrifying Wand: This artifact enters with three charge counters on it.
// {1}, {T}, Remove a charge counter from this artifact: Destroy target creature. Its controller creates a 2/4 white Ox creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRANSMOGRIFYING_WAND, "Transmogrifying Wand", "{3}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::creature()],
                // The creature's controller gets the Ox whether or not it
                // was destroyed (its last known controller if it was).
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::CreateTokens {
                        player: PlayerRef::ControllerOfTarget(0),
                        token: Box::new(token("m19", token_ids::OX_2_4_WHITE)),
                        count: Amount::Fixed(1),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ]),
            )
            .with_text("{1}, {T}, Remove a charge counter from this artifact: Destroy target creature. Its controller creates a 2/4 white Ox creature token. Activate only as a sorcery."),
        )
}
