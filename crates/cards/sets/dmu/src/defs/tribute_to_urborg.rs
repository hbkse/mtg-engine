use crate::helpers::*;
use crate::ids::TRIBUTE_TO_URBORG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tribute to Urborg: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets an additional -1/-1 until end of turn for each instant and sorcery card in your graveyard.
pub fn card() -> CardDefinition {
    let minus_each = || Amount::Scaled(Box::new(count(instant_or_sorcery_in_your_graveyard())), -1);
    CardDefinition::instant(TRIBUTE_TO_URBORG, "Tribute to Urborg", "{1}{B}")
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, -2, -2),
                Effect::when(
                    Condition::Kicked,
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: minus_each(),
                        toughness: minus_each(),
                    },
                ),
            ]),
        )
}
