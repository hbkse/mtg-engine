use crate::helpers::*;
use crate::ids::NEVA_STALKED_BY_NIGHTMARES;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Neva, Stalked by Nightmares: Menace
// When Neva enters, return target creature or enchantment card from your graveyard to your hand.
// Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on Neva, then scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEVA_STALKED_BY_NIGHTMARES,
        "Neva, Stalked by Nightmares",
        "{2}{W}{B}",
        &["Human", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Enchantment]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Neva enters, return target creature or enchantment card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::seq(vec![plus_one(Objects::This, 1), Effect::scry(1)]),
        )
        .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on Neva, then scry 1."),
    )
}
