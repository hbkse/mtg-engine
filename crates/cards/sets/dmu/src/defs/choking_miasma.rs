use crate::helpers::*;
use crate::ids::CHOKING_MIASMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Choking Miasma: Kicker {G} (You may pay an additional {G} as you cast this spell.)
// If this spell was kicked, put a +1/+1 counter on a creature you control.
// All creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHOKING_MIASMA, "Choking Miasma", "{1}{B}{B}")
        .with_ability(Ability::kicker("{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::when(
                    Condition::Kicked,
                    Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                            .named("chosen"),
                        plus_one(Objects::named("chosen"), 1),
                    ]),
                ),
                // Rule 611.2c: the creatures on the battlefield as it resolves.
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(-2),
                },
            ]),
        )
}
