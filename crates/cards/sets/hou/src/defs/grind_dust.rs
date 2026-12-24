use crate::helpers::*;
use crate::ids::GRIND_DUST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;
// Grind // Dust
// Grind ({1}{B}, Sorcery): Put a -1/-1 counter on each of up to two target creatures.
// Dust ({3}{W}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Exile any number of target creatures that have -1/-1 counters on them.
pub fn card() -> CardDefinition {
    let id = GRIND_DUST;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Grind", "{1}{B}").spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            put_counters(Objects::EachTarget, CounterKind::MinusOneMinusOne, 1),
        ),
        CardDefinition::sorcery(id, "Dust", "{3}{W}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![
                    TargetSpec::object(
                        ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne),
                    )
                    .any_number(),
                ],
                Effect::exile(Objects::EachTarget),
            ),
    )
}
