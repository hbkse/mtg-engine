use crate::helpers::*;
use crate::ids::WICKERBOUGH_ELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Wickerbough Elder: This creature enters with a -1/-1 counter on it.
// {G}, Remove a -1/-1 counter from this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WICKERBOUGH_ELDER, "Wickerbough Elder", "{3}{G}", &["Treefolk", "Shaman"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::MinusOneMinusOne,
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{G}, Remove a -1/-1 counter from this creature: Destroy target artifact or enchantment."),
        )
}
