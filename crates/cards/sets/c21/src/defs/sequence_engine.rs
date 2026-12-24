use crate::helpers::*;
use crate::ids::SEQUENCE_ENGINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
// Sequence Engine: {X}, {T}: Exile target creature card with mana value X from a graveyard. Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEQUENCE_ENGINE, "Sequence Engine", "{2}{G}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                fractal_with_counters(Amount::X),
            ]),
        )
        .with_text("{X}, {T}: Exile target creature card with mana value X from a graveyard. Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it. Activate only as a sorcery."),
    )
}
