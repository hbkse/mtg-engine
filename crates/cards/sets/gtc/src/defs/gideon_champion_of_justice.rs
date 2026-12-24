use crate::helpers::*;
use crate::ids::GIDEON_CHAMPION_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, DamageShield, DamageTo, Effect, Objects, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon, Champion of Justice: +1: Put a loyalty counter on Gideon for each creature target opponent controls.
// 0: Until end of turn, Gideon becomes a Human Soldier creature with power and toughness each equal to the number of loyalty counters on him and gains indestructible. He's still a planeswalker. Prevent all damage that would be dealt to him this turn.
// −15: Exile all other permanents.
pub fn card() -> CardDefinition {
    let loyalty = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::Loyalty),
    };
    CardDefinition::planeswalker(
        GIDEON_CHAMPION_OF_JUSTICE,
        "Gideon, Champion of Justice",
        "{2}{W}{W}",
        "Gideon",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::opponent()],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Loyalty,
                count: count(ObjectFilter::creature().controlled_by_target(0)),
            },
        )
        .with_text("+1: Put a loyalty counter on Gideon for each creature target opponent controls."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Human".into(), "Soldier".into()],
                        ..Default::default()
                    }),
                ),
                // Rule 608.2h: the number of loyalty counters is fixed as the
                // ability resolves (it doesn't change later in the turn).
                Effect::set_base_power_toughness(
                    Objects::This,
                    loyalty.clone(),
                    loyalty,
                    true,
                ),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("0: Until end of turn, Gideon becomes a Human Soldier creature with power and toughness each equal to the number of loyalty counters on him and gains indestructible. He's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -15,
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::permanent().other())),
        )
        .with_text("−15: Exile all other permanents."),
    )
}
