use crate::helpers::*;
use crate::ids::PROTECTOR_OF_THE_WASTES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protector of the Wastes: Flying
// When this creature enters or becomes monstrous, exile up to two target artifacts and/or enchantments controlled by different players.
// {4}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROTECTOR_OF_THE_WASTES, "Protector of the Wastes", "{4}{W}{W}", &["Dragon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                ]),
                vec![
                    TargetSpec::object(artifact_or_enchantment())
                        .one_per_controller()
                        .up_to(Amount::Fixed(2)),
                ],
                Effect::exile(Objects::EachTarget),
            )
            .with_text("When this creature enters or becomes monstrous, exile up to two target artifacts and/or enchantments controlled by different players."),
        )
        .with_ability(Ability::monstrosity(3, "{4}{W}"))
}
