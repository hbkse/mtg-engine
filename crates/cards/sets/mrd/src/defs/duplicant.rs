use crate::helpers::*;
use crate::ids::DUPLICANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Duplicant: Imprint — When this creature enters, you may exile target nontoken creature.
// As long as a card exiled with this creature is a creature card, this creature has the power, toughness, and creature types of the last creature card exiled with it. It's still a Shapeshifter.
pub fn card() -> CardDefinition {
    let last = || ObjectFilter::card_in_exile().last_creature_card_exiled_with_source();
    let its = |what: Quantity| Amount::Quantity {
        of: Objects::Matching(last()),
        what,
    };
    let while_exiled = |ability: StaticAbility| {
        self_static(
            Condition::AmountAtLeast {
                amount: count(last()),
                n: 1,
            },
            ability,
        )
    };
    CardDefinition::creature(DUPLICANT, "Duplicant", "{6}", &["Shapeshifter"], 2, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().token(false))],
                Effect::Optional {
                    effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
                },
            )
            .with_text(
                "Imprint — When this creature enters, you may exile target nontoken creature.",
            ),
        )
        .with_ability(while_exiled(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_base_pt_amounts: Some((its(Quantity::Power), its(Quantity::Toughness))),
                add_creature_types_of: Some(Box::new(last())),
                ..CharacteristicChanges::default()
            },
        }))
}
