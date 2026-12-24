use crate::ids::SHREDDERS_ARMOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shredder's Armor: Equipped creature gets +2/+1.
// When this Equipment enters, attach it to target creature you control.
// Equip—Sacrifice another nonland permanent. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHREDDERS_ARMOR, "Shredder's Armor", "{1}{B}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::equip_with(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().not_type(CardType::Land).other(),
            )],
            "Sacrifice another nonland permanent",
            true,
        ))
}
