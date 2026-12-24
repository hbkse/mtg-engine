use crate::helpers::*;
use crate::ids::AETHER_REFINERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Aether Refinery: If you would get one or more {E} (energy counters), you get twice that many {E} instead.
// {T}: You get {E}, then you may pay one or more {E}. If you do, create an X/X black Aetherborn creature token, where X is the amount of {E} paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHER_REFINERY, "Aether Refinery", "{4}{R}{R}")
        // Rule 614.1a: whoever's spell or ability gives them.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put_on_players(
                Some(CounterKind::energy()),
                Who::Any,
                Who::You,
            ),
            instead: Instead::Double,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::energy(PlayerRef::Controller, 1),
                    // Rules 107.14 / 118.12: how many is chosen as it
                    // resolves; paying none is declining.
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::AnyAmountOfEnergy,
                        then: Some(Box::new(Effect::sized_tokens(
                            token("m3c", token_ids::AETHERBORN),
                            Amount::Fixed(1),
                            Amount::X,
                        ))),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("{T}: You get {E}, then you may pay one or more {E}. If you do, create an X/X black Aetherborn creature token, where X is the amount of {E} paid this way."),
        )
}
