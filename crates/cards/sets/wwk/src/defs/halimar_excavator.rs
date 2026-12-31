use crate::helpers::*;
use crate::ids::HALIMAR_EXCAVATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Halimar Excavator: Whenever this creature or another Ally you control enters, target player mills X cards, where X is the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALIMAR_EXCAVATOR, "Halimar Excavator", "{1}{U}", &["Human", "Wizard", "Ally"], 1, 3).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: count(ObjectFilter::permanent().you_control().subtype("Ally")),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, target player mills X cards, where X is the number of Allies you control."),
    )
}
