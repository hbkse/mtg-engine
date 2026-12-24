use crate::helpers::*;
use crate::ids::TRIGON_OF_MENDING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trigon of Mending: This artifact enters with three charge counters on it.
// {W}{W}, {T}: Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Target player gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIGON_OF_MENDING, "Trigon of Mending", "{2}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{W}{W}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{W}{W}, {T}: Put a charge counter on this artifact."),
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
                vec![TargetSpec::player()],
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text(
                "{2}, {T}, Remove a charge counter from this artifact: Target player gains 3 life.",
            ),
        )
}
