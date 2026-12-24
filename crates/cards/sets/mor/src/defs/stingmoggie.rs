use crate::helpers::*;
use crate::ids::STINGMOGGIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Stingmoggie: This creature enters with two +1/+1 counters on it.
// {3}{R}, Remove a +1/+1 counter from this creature: Destroy target artifact or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STINGMOGGIE, "Stingmoggie", "{3}{R}", &["Elemental"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{R}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}{R}, Remove a +1/+1 counter from this creature: Destroy target artifact or land."),
        )
}
