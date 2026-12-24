use crate::helpers::*;
use crate::ids::GEISTFLAME_RESERVOIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Geistflame Reservoir: Whenever you cast an instant or sorcery spell, put a charge counter on this artifact.
// {1}{R}, {T}, Remove any number of charge counters from this artifact: It deals that much damage to any target.
// {1}{R}, {T}: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GEISTFLAME_RESERVOIR, "Geistflame Reservoir", "{2}{R}")
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{R}"),
                    Cost::Tap,
                    Cost::RemoveXCounters(named("charge")),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("{1}{R}, {T}, Remove any number of charge counters from this artifact: It deals that much damage to any target."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("{1}{R}, {T}: Exile the top card of your library. You may play that card this turn."),
        )
}
