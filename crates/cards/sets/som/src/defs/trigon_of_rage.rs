use crate::helpers::*;
use crate::ids::TRIGON_OF_RAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trigon of Rage: This artifact enters with three charge counters on it.
// {R}{R}, {T}: Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Target creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIGON_OF_RAGE, "Trigon of Rage", "{2}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{R}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{R}{R}, {T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, 3, 0),
            )
            .with_text("{2}, {T}, Remove a charge counter from this artifact: Target creature gets +3/+0 until end of turn."),
        )
}
