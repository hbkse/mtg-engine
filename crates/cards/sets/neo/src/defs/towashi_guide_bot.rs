use crate::helpers::*;
use crate::ids::TOWASHI_GUIDE_BOT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Towashi Guide-Bot: When this creature enters, put a +1/+1 counter on target creature you control.
// {4}, {T}: Draw a card. This ability costs {1} less to activate for each modified creature you control. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWASHI_GUIDE_BOT,
        "Towashi Guide-Bot",
        "{4}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(creatures_you_control().modified(true))),
            ..ActivatedAbility::new(vec![mana("{4}"), Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text("{4}, {T}: Draw a card. This ability costs {1} less to activate for each modified creature you control. (Equipment, Auras you control, and counters are modifications.)"),
    )
}
