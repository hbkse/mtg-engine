use crate::helpers::*;
use crate::ids::MUDBUTTON_CURSETOSSER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mudbutton Cursetosser: As an additional cost to cast this spell, behold a Goblin or pay {2}. (To behold a Goblin, choose a Goblin you control or reveal a Goblin card from your hand.)
// This creature can't block.
// When this creature dies, destroy target creature an opponent controls with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUDBUTTON_CURSETOSSER,
        "Mudbutton Cursetosser",
        "{B}",
        &["Goblin", "Warlock"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Goblin"),
        mana: cost("{2}"),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(opponents_creature().max_power(2))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature dies, destroy target creature an opponent controls with power 2 or less."),
    )
}
